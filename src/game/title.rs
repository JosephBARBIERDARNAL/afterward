//! The scene the main menu stands over: the hero at the left of the screen,
//! looking far off at the sky `effects.title.scene` names. It is painted
//! whole by `shaders/title.wgsl` on a node covering the window, under every
//! other node, and stays up under the settings and controls the main menu
//! opens.

use super::*;
use crate::data::TitleScene;
use bevy::{render::render_resource::AsBindGroup, shader::ShaderRef};

pub(super) const SHADER_PATH: &str = "shaders/title.wgsl";

pub(super) struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<TitleMaterial>::default());
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct TitleMaterial {
    /// x: which scene the shader paints.
    #[uniform(0)]
    scene: Vec4,
}

impl UiMaterial for TitleMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }
}

#[derive(Component)]
pub(super) struct TitleBackdrop;

pub(super) fn spawn_the_title(
    mut commands: Commands,
    data: Res<GameData>,
    mut materials: ResMut<Assets<TitleMaterial>>,
) {
    let scene = match data.gameplay.effects.title.scene {
        TitleScene::Tide => 0.0,
        TitleScene::Aurora => 1.0,
        TitleScene::EmberMoon => 2.0,
    };
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        MaterialNode(materials.add(TitleMaterial {
            scene: Vec4::new(scene, 0.0, 0.0, 0.0),
        })),
        // Under the veil, the menus and everything else on the screen.
        GlobalZIndex(-1),
        Visibility::Hidden,
        Pickable::IGNORE,
        TitleBackdrop,
    ));
}

pub(super) fn show_the_title(
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    mut backdrops: Query<&mut Visibility, With<TitleBackdrop>>,
) {
    let shown = settings_return.over_the_title(*screen.get());
    for mut visibility in &mut backdrops {
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}
