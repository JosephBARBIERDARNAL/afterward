//! How a room is lit (`lighting:` of `config/gameplay.yaml`).
//!
//! The room camera draws the world and `shaders/lighting.wgsl` lights it as a
//! full-screen pass: everything is drawn in its chapter's mood, darker, and
//! every `Light` in view adds back what it reaches, cut by the platforms'
//! shadows. Bright, saturated pixels keep their own light. The backdrop is
//! told apart from the room by its alpha: its layers leave the cleared
//! alpha of 0 untouched (`CityLightsMaterial`), where anything else drawn
//! raises it to 1, so the pass lights the two apart.
//!
//! What must never be darkened (damage numbers, health bars, effects) is
//! `Unlit`: a second camera, riding the first, draws it over the lit picture,
//! then blooms whatever burns brighter than white and blurs the view behind a
//! menu. Both draw into the room's picture, which the screen camera
//! (`camera::ScreenCamera`) shows in the window under the interface.

use super::*;
use bevy::{
    app::{HierarchyPropagatePlugin, Propagate},
    camera::{RenderTarget, visibility::RenderLayers},
    gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore},
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
};

mod ambience;
mod lights;
mod pass;

#[cfg(test)]
#[cfg(all(test, debug_assertions))]
pub(super) use ambience::Speck;
pub(super) use ambience::{OfTheAir, SILHOUETTE_Z, Silhouette};
pub(super) use lights::{Light, flare, light_the_world, tinted};

pub(super) const SHADER_PATH: &str = "shaders/lighting.wgsl";
/// An effect played this far forward or further stands over the bodies, and
/// is drawn over the light with them.
pub(super) const UNLIT_FROM_Z: f32 = 5.0;
/// The render layer `Unlit` things are drawn on.
const UNLIT_LAYER: usize = 1;
/// How many lights, platforms and bodies the pass takes at once: the
/// strongest, the nearest and the ones in view.
const MAX_LIGHTS: usize = 40;
const MAX_OCCLUDERS: usize = 64;
const MAX_CASTERS: usize = 24;

pub(super) struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            pass::LightingPassPlugin,
            HierarchyPropagatePlugin::<RenderLayers>::new(PostUpdate),
        ))
        .init_resource::<LightLevel>()
        .init_resource::<ShownRoom>()
        .init_resource::<ambience::SearchlightBeam>()
        .init_resource::<ambience::SpeckShapes>()
        .add_systems(Startup, draw_gizmos_unlit)
        .add_systems(
            Update,
            (
                find_the_shown_room.before(ambience::fill_the_room),
                lights::light_the_world,
                lights::light_the_devices,
                lights::fade_the_flares,
                dim_for_the_moment,
                ambience::fill_the_room,
                ambience::drift_the_particles,
                ambience::move_the_sky,
                ambience::hang_the_beacons,
            ),
        )
        .add_systems(
            PostUpdate,
            (
                ride_the_room_camera,
                gather_the_light.after(TransformSystems::Propagate),
            ),
        );
    }
}

/// Drawn over the lit picture rather than lit, with everything hanging from
/// it: damage numbers, health bars, effects.
#[derive(Component, Default)]
#[require(Propagate<RenderLayers> = Propagate(RenderLayers::layer(UNLIT_LAYER)))]
pub(super) struct Unlit;

/// The camera drawing `Unlit` things over the lit picture.
#[derive(Component)]
pub(super) struct UnlitCamera;

/// The cameras, spawned together: the room camera, lit by `LightingPass`,
/// and the one drawing over it.
pub(super) fn camera_bundles(data: &GameData) -> (impl Bundle, impl Bundle) {
    let bloom = &data.gameplay.lighting.bloom;
    (
        (
            bevy::camera::Hdr,
            LightingPass::default(),
            // The backdrop is told from the room by the alpha it leaves.
            Camera {
                clear_color: ClearColorConfig::Custom(Color::BLACK.with_alpha(0.0)),
                ..default()
            },
        ),
        (
            Camera2d,
            Camera {
                order: 1,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            bevy::camera::Hdr,
            RenderLayers::layer(UNLIT_LAYER),
            bevy::post_process::bloom::Bloom {
                intensity: bloom.intensity,
                prefilter: bevy::post_process::bloom::BloomPrefilter {
                    threshold: bloom.threshold,
                    threshold_softness: bloom.softness,
                },
                composite_mode: bevy::post_process::bloom::BloomCompositeMode::Additive,
                ..bevy::post_process::bloom::Bloom::NATURAL
            },
            pause_blur::PauseBlur::default(),
            UnlitCamera,
            Transform::default(),
        ),
    )
}

/// The debug overlays are drawn over the light, never in it.
fn draw_gizmos_unlit(mut store: ResMut<GizmoConfigStore>) {
    store
        .config_mut::<DefaultGizmoConfigGroup>()
        .0
        .render_layers = RenderLayers::layer(UNLIT_LAYER);
}

/// What of the room camera the unlit camera copies, and its own of it.
type RoomView = (
    Ref<'static, Projection>,
    Ref<'static, Camera>,
    Option<Ref<'static, RenderTarget>>,
);
type UnlitView = (Entity, &'static mut Projection, &'static mut Camera);

/// The unlit camera hangs from the room camera, so it follows it; this gives
/// it the same view of the world and the same place in the window.
fn ride_the_room_camera(
    room_camera: Query<RoomView, With<RoomCamera>>,
    mut unlit: Query<UnlitView, (With<UnlitCamera>, Without<RoomCamera>)>,
    mut commands: Commands,
) {
    let Ok((projection, camera, target)) = room_camera.single() else {
        return;
    };
    for (entity, mut own_projection, mut own_camera) in &mut unlit {
        if projection.is_changed() {
            *own_projection = (*projection).clone();
        }
        if camera.is_changed() {
            own_camera.viewport.clone_from(&camera.viewport);
        }
        if let Some(target) = target.as_ref().filter(|target| target.is_changed()) {
            commands.entity(entity).insert((**target).clone());
        }
    }
}

/// What the lighting pass is handed each frame: the view, the mood, and the
/// lights, platforms and bodies in it. Each light is three rows of
/// `lights`: where it is, how far it reaches and how bright (`x, y, radius,
/// intensity`); its colour and whether platforms cut it (below 0: how deep it
/// sinks into them first); and the far end of
/// a light drawn along a line, the width of a beam and the share of it the
/// backdrop takes (below 0: the mood's).
#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(super) struct LightingPass {
    /// The world rectangle in view: its bottom-left corner and size.
    view: Vec4,
    /// How much of the light is laid on (0 draws the picture as it is), the
    /// world units of one art pixel, the bands a falloff is cut into, and
    /// the time in seconds.
    settings: Vec4,
    ambient: Vec4,
    /// The backdrop's colour and the share of the lights it takes.
    backdrop: Vec4,
    emissive: Vec4,
    /// The shade each platform casts on the backdrop: its offset, its reach
    /// and its strength.
    shade: Vec4,
    /// A body's shadow on the floor: half its width, how deep it reaches
    /// into the floor, its strength, and how high it fades out.
    contact: Vec4,
    /// The backdrop's own grade: saturation, contrast, and the brightness
    /// its contrast is drawn in about.
    backdrop_grade: Vec4,
    /// Saturation, contrast, how strong the tint is, and the vignette.
    grade: Vec4,
    tint: Vec4,
    /// What keeps the pale edges of a blacked-out room from going out: its
    /// colour and how bright it is everywhere, then where the hero stands, how
    /// far it is brighter round them, and by how much.
    hint: Vec4,
    hinted: Vec4,
    /// How many lights, platforms and bodies are in use.
    counts: UVec4,
    lights: [Vec4; MAX_LIGHTS * 3],
    /// Each platform's left, bottom, right and top.
    occluders: [Vec4; MAX_OCCLUDERS],
    /// Each body: the middle of its feet, the floor it stands over, and how
    /// dark its shadow is.
    casters: [Vec4; MAX_CASTERS],
}

impl Default for LightingPass {
    fn default() -> Self {
        Self {
            view: Vec4::ZERO,
            settings: Vec4::ZERO,
            ambient: Vec4::ONE,
            backdrop: Vec4::ONE,
            emissive: Vec4::ZERO,
            shade: Vec4::ZERO,
            contact: Vec4::ZERO,
            backdrop_grade: Vec4::new(1.0, 1.0, 0.0, 0.0),
            grade: Vec4::new(1.0, 1.0, 0.0, 0.0),
            tint: Vec4::ZERO,
            hint: Vec4::ZERO,
            hinted: Vec4::ZERO,
            counts: UVec4::ZERO,
            lights: [Vec4::ZERO; MAX_LIGHTS * 3],
            occluders: [Vec4::ZERO; MAX_OCCLUDERS],
            casters: [Vec4::ZERO; MAX_CASTERS],
        }
    }
}

/// How much of the room's light is laid on, 1 as its mood has it, and how
/// dark the whole of it stands: what a moment asks of the light this frame.
/// The death scene lets it go; anything may dim it, and a
/// won room lifts it a little.
#[derive(Resource)]
pub(super) struct LightLevel {
    pub(super) dim: f32,
}

impl Default for LightLevel {
    fn default() -> Self {
        Self { dim: 1.0 }
    }
}

/// The room's lights die with the player: as the death scene closes in,
/// everything but the body sinks into the dark, before the screen goes black.
/// A room whose fight is won settles instead: its light lifts a little,
/// easing in (`moments.room_won`), and drops back the moment another room
/// opens.
fn dim_for_the_moment(
    (data, session, time): (Res<GameData>, Res<RunSession>, Res<Time<Real>>),
    mut level: ResMut<LightLevel>,
    player: Query<&PlayerBody>,
    mut calm: Local<f32>,
) {
    let won = &data.gameplay.moments.room_won;
    *calm = if session.room_cleared && session.world_loaded && session.has_enemies(&data) {
        (*calm + time.delta_secs() / won.calm_ease_s.max(f32::EPSILON)).min(1.0)
    } else if session.walked_in {
        // Walked out of, the room's light goes back down as it lifted.
        (*calm - time.delta_secs() / won.calm_ease_s.max(f32::EPSILON)).max(0.0)
    } else {
        0.0
    };
    let settled = 1.0 + won.calm_lift * *calm * *calm * (3.0 - 2.0 * *calm);
    let death = &data.gameplay.moments.death;
    let dying = player
        .iter()
        .find_map(|player| player.dying_s)
        .map_or(0.0, |dying_s| {
            (dying_s / death.iris_from_s.max(f32::EPSILON)).clamp(0.0, 1.0)
        });
    let dim = (1.0 - data.gameplay.lighting.death_dim * dying) * settled;
    // Compared bit for bit, so the level is only marked changed when it is.
    if level.dim.to_bits() != dim.to_bits() {
        level.dim = dim;
    }
}

/// The room on show and the chapter it stands in, which the light is laid
/// over: the one being played, or the one the editor edits (`editor`, which
/// writes it itself).
#[derive(Resource, Default)]
pub(super) struct ShownRoom(pub(super) Option<PlannedRoom>);

/// Takes the room on show from the run, but in the editor.
fn find_the_shown_room(
    session: Res<RunSession>,
    #[cfg(debug_assertions)] screen: Res<State<GameScreen>>,
    mut shown: ResMut<ShownRoom>,
) {
    #[cfg(debug_assertions)]
    if *screen.get() == GameScreen::Editor {
        return;
    }
    let room = session.world_loaded.then_some(PlannedRoom {
        room_id: session.room_id,
        chapter_id: session.chapter_id,
    });
    if shown.0 != room {
        shown.0 = room;
    }
}

/// What of the run decides how its room is lit.
#[derive(SystemParam)]
struct Stage<'w> {
    data: Res<'w, GameData>,
    shown: Res<'w, ShownRoom>,
    screen: Res<'w, State<GameScreen>>,
    settings_return: Res<'w, SettingsReturn>,
    veil: Res<'w, SkylineVeil>,
    menus: Res<'w, skyline::MenusChapter>,
    time: Res<'w, Time<Real>>,
    level: Res<'w, LightLevel>,
}

/// What stands in the room: its lights, its platforms and its bodies.
#[derive(SystemParam)]
struct Lit<'w, 's> {
    lights: Query<
        'w,
        's,
        (
            &'static Light,
            &'static GlobalTransform,
            Option<&'static InheritedVisibility>,
        ),
    >,
    surfaces: Query<'w, 's, &'static PlatformSurface>,
    player: Query<'w, 's, &'static Transform, With<PlayerBody>>,
    enemies: Query<'w, 's, (&'static Transform, &'static EnemyBody, &'static Sprite)>,
}

/// Fills the lighting pass from the room as it stands this frame.
fn gather_the_light(
    stage: Stage,
    lit: Lit,
    mut camera: Query<(&GlobalTransform, &Projection, &mut LightingPass), With<RoomCamera>>,
) {
    let Stage {
        data,
        shown,
        screen,
        settings_return,
        veil,
        menus,
        time,
        level,
    } = stage;
    let Lit {
        lights,
        surfaces,
        player,
        enemies,
    } = lit;
    let Ok((camera_transform, projection, mut pass)) = camera.single_mut() else {
        return;
    };
    let Projection::Orthographic(orthographic) = projection else {
        return;
    };
    let config = &data.gameplay.lighting;
    let center = camera_transform.translation().truncate();
    let view = Rect::from_center_size(
        center + orthographic.area.center(),
        orthographic.area.size(),
    );
    // The skyline behind the menus and over a chapter crossing is drawn as the backdrop
    // of the chapter it shows (`MenusChapter`, or the one entered), in that chapter's mood and
    // with none of the room's lights, which it covers as the veil rises.
    let over_the_skyline = settings_return.over_the_skyline(*screen.get());
    let veil = veil.0.clamp(0.0, 1.0);
    let strength = if over_the_skyline || veil > 0.0 || shown.0.is_some() {
        1.0
    } else {
        0.0
    };
    let room_share = if over_the_skyline { 0.0 } else { 1.0 - veil };
    let skyline = data.chapters.get(&menus.id(&data));
    let chapter = match (over_the_skyline, shown.0) {
        (false, Some(shown)) => Some(data.chapter(shown.chapter_id)),
        _ => skyline,
    }
    .unwrap_or_else(|| data.chapter(1));
    let mood = &chapter.mood;
    let dim = if over_the_skyline { 1.0 } else { level.dim };
    let h = H_WORLD_UNITS;

    pass.view = Vec4::new(view.min.x, view.min.y, view.width(), view.height());
    pass.settings = Vec4::new(
        strength,
        h / config.pixels_per_h,
        config.bands,
        time.elapsed_secs(),
    );
    pass.ambient =
        (LinearRgba::from(Color::from(mood.ambient)).to_vec3() * mood.ambient_level * dim)
            .extend(0.0);
    pass.backdrop =
        (LinearRgba::from(Color::from(mood.backdrop)).to_vec3() * mood.backdrop_level * dim)
            .extend(mood.backdrop_light);
    (pass.hint, pass.hinted) = default();
    if let Some(blackout) = &chapter.blackout {
        let quiet = LinearRgba::from(Color::from(blackout.quiet_color())).to_vec3() * dim;
        let hint = &blackout.edge_hint;
        pass.hint = (quiet * room_share).extend(hint.level);
        if let Ok(hero) = player.single() {
            pass.hinted = hero
                .translation
                .truncate()
                .extend(hint.near_radius_h * h)
                .extend(hint.near_level);
        }
        pass.backdrop += (quiet * blackout.glimpse.crossing_light * veil).extend(0.0);
    }
    let emissive = &config.emissive;
    pass.emissive = Vec4::new(
        emissive.brightness,
        emissive.saturation,
        emissive.softness,
        emissive.gain,
    );
    let shade = mood
        .backdrop_shade
        .as_ref()
        .unwrap_or(&config.backdrop_shade);
    pass.shade = Vec4::new(
        shade.offset_h[0] * h,
        shade.offset_h[1] * h,
        shade.reach_h * h,
        shade.strength * room_share,
    );
    let contact = &config.contact_shadow;
    pass.contact = Vec4::new(
        contact.half_width_h * h,
        contact.depth_h * h,
        contact.strength,
        contact.fade_height_h * h,
    );
    let backdrop_grade = &mood.backdrop_grade;
    pass.backdrop_grade = Vec4::new(
        backdrop_grade.saturation,
        backdrop_grade.contrast,
        backdrop_grade.pivot,
        0.0,
    );
    pass.grade = Vec4::new(
        mood.saturation,
        mood.contrast,
        mood.tint_strength,
        mood.vignette,
    );
    pass.tint = LinearRgba::from(Color::from(mood.tint)).to_vec4();

    // The lights in reach of the view, the brightest first.
    let mut in_view = lights
        .iter()
        .filter(|(_, _, visibility)| visibility.is_none_or(|visible| visible.get()))
        .filter_map(|(light, transform, _)| {
            let at = transform.translation().truncate() + light.offset_h * h;
            let reach = light.radius_h * h + light.reach_h.length() * h + light.beam_width_h * h;
            let near = view.inflate(reach);
            (light.intensity > 0.0 && near.contains(at)).then_some((light, at))
        })
        .collect::<Vec<_>>();
    in_view.sort_by(|(first, _), (second, _)| second.intensity.total_cmp(&first.intensity));
    in_view.truncate(MAX_LIGHTS);
    // Three slots a light: where it stands, its colour, its reach.
    for ([place, color, reach], (light, at)) in
        pass.lights.as_chunks_mut::<3>().0.iter_mut().zip(&in_view)
    {
        *place = Vec4::new(at.x, at.y, light.radius_h * h, light.intensity * room_share);
        *color = light.color.to_vec3().extend(if !light.shadows {
            0.0
        } else if light.soak_h > 0.0 {
            -light.soak_h * h
        } else {
            1.0
        });
        *reach = Vec4::new(
            light.reach_h.x * h,
            light.reach_h.y * h,
            // A beam's width, or below 0 the cosine an aimed line spreads to.
            light.spread_deg.map_or(light.beam_width_h * h, |degrees| {
                -degrees.to_radians().cos().max(0.01)
            }),
            light.backdrop_share.unwrap_or(-1.0),
        );
    }

    // The platforms standing square near the view cut the light and shade
    // the backdrop.
    let near = view.inflate(6.0 * h);
    let mut solids = surfaces
        .iter()
        .filter(|surface| surface.tilt.is_none())
        .map(|surface| Rect::new(surface.left, surface.bottom, surface.right, surface.top))
        .filter(|bounds| !near.intersect(*bounds).is_empty())
        .collect::<Vec<_>>();
    if chapter.blackout.is_some() {
        // Where light is all there is to see by, the ones left out must not
        // be ones it would leak through.
        let off = |bounds: &Rect| bounds.center().clamp(view.min, view.max) - bounds.center();
        solids.sort_by(|a, b| off(a).length_squared().total_cmp(&off(b).length_squared()));
    }
    let mut occluders = 0_usize;
    for (slot, bounds) in pass.occluders.iter_mut().zip(solids) {
        *slot = Vec4::new(bounds.min.x, bounds.min.y, bounds.max.x, bounds.max.y);
        occluders += 1;
    }

    // Every body darkens the floor under it, less the higher it stands.
    let bodies = player
        .iter()
        .map(|transform| {
            (
                transform.translation.truncate() - Vec2::Y * h / 2.0,
                contact.half_width_h * h,
            )
        })
        .chain(enemies.iter().map(|(transform, enemy, sprite)| {
            let width = (enemy.hurtbox_size.x * 0.6).clamp(0.3 * h, 1.6 * h);
            // A body still coming in, or fading where it fell, casts as
            // much shadow as it shows.
            (
                Vec2::new(
                    transform.translation.x,
                    transform.translation.y - enemy.feet_offset,
                ),
                width * sprite.color.alpha(),
            )
        }));
    let mut casters = 0;
    for (feet, half_width) in bodies {
        if casters == MAX_CASTERS || half_width <= 0.05 * h || !near.contains(feet) {
            continue;
        }
        let floor = surfaces
            .iter()
            .filter(|surface| {
                surface.tilt.is_none()
                    && surface.left <= feet.x
                    && feet.x <= surface.right
                    && surface.top <= feet.y + 2.0
            })
            .map(|surface| surface.top)
            .fold(f32::NEG_INFINITY, f32::max);
        if !floor.is_finite() {
            continue;
        }
        let height = feet.y - floor;
        let darkness = (1.0 - height / (contact.fade_height_h * h)).clamp(0.0, 1.0);
        if darkness <= 0.0 {
            continue;
        }
        let Some(slot) = pass.casters.get_mut(casters) else {
            break;
        };
        *slot = Vec4::new(feet.x, floor, half_width, darkness);
        casters += 1;
    }
    pass.counts = UVec4::new(in_view.len() as u32, occluders as u32, casters as u32, 0);
}
