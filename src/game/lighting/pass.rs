//! How `LightingPass` is drawn: the light is worked out once per art pixel
//! into a small grid (`light` in `shaders/lighting.wgsl`), then laid over
//! every screen pixel from it (`fragment`). The light falls in whole art
//! pixels, so working it out per screen pixel would only repeat it, as many
//! times over as a large window has screen pixels to an art pixel.

use super::{LightingPass, SHADER_PATH};
use bevy::{
    core_pipeline::{Core2dSystems, FullscreenShader, schedule::Core2d, tonemapping::tonemapping},
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponentPlugin, UniformComponentPlugin,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::ViewTarget,
    },
};

/// Both cameras draw in HDR, and so does the light.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// The most art pixels the grid spans either way: far more than any view
/// the editor zooms out to.
const MAX_GRID: u32 = 2048;

pub(super) struct LightingPassPlugin;

impl Plugin for LightingPassPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<LightingPass>::default(),
            UniformComponentPlugin::<LightingPass>::default(),
        ));
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_pipelines)
            .add_systems(
                Render,
                prepare_light_grids.in_set(RenderSystems::PrepareResources),
            )
            .add_systems(
                Core2d,
                light_the_view
                    .in_set(Core2dSystems::PostProcess)
                    .before(tonemapping),
            );
    }
}

/// The grid a view's light is worked out in: what reaches the room, and
/// what reaches the backdrop.
#[derive(Component)]
struct LightGrid {
    room: CachedTexture,
    backdrop: CachedTexture,
}

#[derive(Resource)]
struct LightingPipelines {
    light_layout: BindGroupLayoutDescriptor,
    light: CachedRenderPipelineId,
    lay_layout: BindGroupLayoutDescriptor,
    lay: CachedRenderPipelineId,
    sampler: Sampler,
}

fn init_pipelines(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    let shader = asset_server.load(SHADER_PATH);
    let light_layout = BindGroupLayoutDescriptor::new(
        "light_grid_bind_group_layout",
        &BindGroupLayoutEntries::single(
            ShaderStages::FRAGMENT,
            uniform_buffer::<LightingPass>(true),
        ),
    );
    let lay_layout = BindGroupLayoutDescriptor::new(
        "lighting_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<LightingPass>(true),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
            ),
        ),
    );
    let target = Some(ColorTargetState {
        format: FORMAT,
        blend: None,
        write_mask: ColorWrites::ALL,
    });
    let light = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("light_grid_pipeline".into()),
        layout: vec![light_layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: shader.clone(),
            entry_point: Some("light".into()),
            targets: vec![target.clone(), target.clone()],
            ..default()
        }),
        ..default()
    });
    let lay = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("lighting_pipeline".into()),
        layout: vec![lay_layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader,
            entry_point: Some("fragment".into()),
            targets: vec![target],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(LightingPipelines {
        light_layout,
        light,
        lay_layout,
        lay,
        sampler: render_device.create_sampler(&SamplerDescriptor::default()),
    });
}

/// Gives each lit view a grid as large as the art pixels in its view, and
/// the one on either side.
fn prepare_light_grids(
    mut commands: Commands,
    views: Query<(Entity, &LightingPass)>,
    mut texture_cache: ResMut<TextureCache>,
    render_device: Res<RenderDevice>,
) {
    for (entity, pass) in &views {
        let pixel = pass.settings.y;
        let size = if pixel > 0.0 {
            (Vec2::new(pass.view.z, pass.view.w) / pixel)
                .ceil()
                .as_uvec2()
                + UVec2::splat(3)
        } else {
            UVec2::ONE
        }
        .clamp(UVec2::ONE, UVec2::splat(MAX_GRID));
        let mut texture = |label: &'static str| {
            texture_cache.get(
                &render_device,
                TextureDescriptor {
                    label: Some(label),
                    size: Extent3d {
                        width: size.x,
                        height: size.y,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: FORMAT,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
            )
        };
        let room = texture("room_light_grid");
        let backdrop = texture("backdrop_light_grid");
        commands.entity(entity).insert(LightGrid { room, backdrop });
    }
}

/// Works the view's light out in its grid, then lays it over the picture.
fn light_the_view(
    view: ViewQuery<(&ViewTarget, &DynamicUniformIndex<LightingPass>, &LightGrid)>,
    pipelines: Option<Res<LightingPipelines>>,
    pipeline_cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<LightingPass>>,
    render_device: Res<RenderDevice>,
    mut render_context: RenderContext,
) {
    let Some(pipelines) = pipelines else {
        return;
    };
    let (target, uniform_index, grid) = view.into_inner();
    let (Some(light), Some(lay), Some(uniform)) = (
        pipeline_cache.get_render_pipeline(pipelines.light),
        pipeline_cache.get_render_pipeline(pipelines.lay),
        uniforms.uniforms().binding(),
    ) else {
        return;
    };

    let light_bind_group = render_device.create_bind_group(
        "light_grid_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipelines.light_layout),
        &BindGroupEntries::single(uniform.clone()),
    );
    {
        let attachments = [&grid.room, &grid.backdrop].map(|texture| {
            Some(RenderPassColorAttachment {
                view: &texture.default_view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })
        });
        let mut pass = render_context
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("light_grid_pass"),
                color_attachments: &attachments,
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        pass.set_pipeline(light);
        pass.set_bind_group(0, &light_bind_group, &[uniform_index.index()]);
        pass.draw(0..3, 0..1);
    }

    let post_process = target.post_process_write();
    let lay_bind_group = render_device.create_bind_group(
        "lighting_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipelines.lay_layout),
        &BindGroupEntries::sequential((
            uniform,
            post_process.source,
            &pipelines.sampler,
            &grid.room.default_view,
            &grid.backdrop.default_view,
        )),
    );
    let mut pass = render_context
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("lighting_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    pass.set_pipeline(lay);
    pass.set_bind_group(0, &lay_bind_group, &[uniform_index.index()]);
    pass.draw(0..3, 0..1);
}
