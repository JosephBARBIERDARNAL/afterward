//! The scene the main menu stands over, laid over the chapter's skyline: the
//! aurora, and the hero sitting on a rooftop's edge, looking far off. It is
//! painted whole by `shaders/title.wgsl` on a node covering the window,
//! under every other node, and stays up under the settings and controls the
//! main menu opens.
//!
//! The game opens on the scene alone, with a slowly blinking prompt to press
//! a button. A press jolts through the hero's threads, and once that has run
//! through him the menu's buttons come up.

use super::*;
use crate::game::{fonts::FontRole, ui_style::DESCRIPTION_COLOR};
use bevy::{
    input::gamepad::Gamepad,
    render::render_resource::{AsBindGroup, BlendState, RenderPipelineDescriptor},
    shader::ShaderRef,
    text::FontSize,
    ui_render::{UiMaterialPlugin, ui_material::UiMaterialKey},
};

pub(super) const SHADER_PATH: &str = "shaders/title.wgsl";
/// How long the jolt runs before the menu comes up, in seconds.
const WAKING_S: f32 = 1.0;
/// How long one slow blink of the prompt takes, in seconds.
const PROMPT_BLINK_S: f32 = 2.6;

pub(super) struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<TitleMaterial>::default())
            .init_resource::<Title>();
    }
}

/// Where the opening screen stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum TitleStage {
    /// The scene alone, waiting for a press.
    #[default]
    Waiting,
    /// A button was pressed: the jolt runs through the hero.
    Waking,
    /// The menu is up. Coming back to the main menu later finds it so.
    Awake,
}

#[derive(Resource, Default)]
pub(super) struct Title {
    pub(super) stage: TitleStage,
    /// When the press came, on the clock the shaders read.
    woke_at_s: f32,
}

impl Title {
    pub(super) fn wake(&mut self, time: &Time) {
        self.stage = TitleStage::Waking;
        self.woke_at_s = time.elapsed_secs_wrapped();
    }
}

/// Whether the menus take input: anywhere but on the opening screen before
/// its buttons are up.
pub(super) fn menu_is_up(screen: Res<State<GameScreen>>, title: Res<Title>) -> bool {
    *screen.get() != GameScreen::MainMenu || title.stage == TitleStage::Awake
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct TitleMaterial {
    /// x: when a button woke the screen, on the shaders' clock.
    #[uniform(0)]
    woke: Vec4,
}

impl UiMaterial for TitleMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    /// Drawn premultiplied, so the aurora and the threads add their light to
    /// the skyline under them while the hero and his rooftop cover it.
    fn specialize(descriptor: &mut RenderPipelineDescriptor, _key: UiMaterialKey<Self>) {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
            }
        }
    }
}

#[derive(Component)]
pub(super) struct TitleBackdrop;

/// "PRESS A BUTTON", under the scene while it waits.
#[derive(Component)]
pub(super) struct TitlePrompt;

/// Long before the clock starts: no jolt until a press.
const NEVER_WOKEN_S: f32 = -1000.0;

pub(super) fn spawn_the_title(
    mut commands: Commands,
    mut materials: ResMut<Assets<TitleMaterial>>,
) {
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
            woke: Vec4::new(NEVER_WOKEN_S, 0.0, 0.0, 0.0),
        })),
        // Under the veil, the menus and everything else on the screen.
        GlobalZIndex(-1),
        Visibility::Hidden,
        Pickable::IGNORE,
        TitleBackdrop,
    ));
    commands.spawn((
        Text::new("PRESS A BUTTON"),
        TextFont {
            font_size: FontSize::Px(30.0),
            ..default()
        },
        TextLayout::justify(Justify::Center),
        TextColor(DESCRIPTION_COLOR),
        TextShadow {
            offset: Vec2::splat(2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.7),
        },
        FontRole::Display,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: Val::Vh(9.0),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        TitlePrompt,
    ));
}

/// Any key, mouse button or pad button wakes the waiting screen.
pub(super) fn wake_the_title(
    screen: Res<State<GameScreen>>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    gamepads: Query<&Gamepad>,
    mut title: ResMut<Title>,
    mut sounds: ResMut<SoundQueue>,
) {
    if *screen.get() != GameScreen::MainMenu {
        return;
    }
    match title.stage {
        TitleStage::Waiting => {
            let pressed = keys.get_just_pressed().next().is_some()
                || mouse.is_some_and(|mouse| mouse.get_just_pressed().next().is_some())
                || gamepads
                    .iter()
                    .any(|pad| pad.get_just_pressed().next().is_some());
            if pressed {
                title.wake(&time);
                sounds.push(SoundCue::UiConfirm);
            }
        }
        TitleStage::Waking if time.elapsed_secs_wrapped() - title.woke_at_s >= WAKING_S => {
            title.stage = TitleStage::Awake;
        }
        TitleStage::Waking | TitleStage::Awake => {}
    }
}

/// Shows the scene where it belongs, and tells the shader when the press
/// came.
pub(super) fn show_the_title(
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    title: Res<Title>,
    mut materials: ResMut<Assets<TitleMaterial>>,
    mut backdrops: Query<(&mut Visibility, &MaterialNode<TitleMaterial>), With<TitleBackdrop>>,
) {
    let shown = settings_return.over_the_title(*screen.get());
    for (mut backdrop, material) in &mut backdrops {
        backdrop.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        if title.is_changed() {
            let woke = match title.stage {
                TitleStage::Waiting => NEVER_WOKEN_S,
                TitleStage::Waking | TitleStage::Awake => title.woke_at_s,
            };
            if let Some(mut material) = materials.get_mut(&material.0) {
                material.woke.x = woke;
            }
        }
    }
}

/// Blinks the prompt, slowly, while the opening screen waits.
pub(super) fn blink_the_prompt(
    screen: Res<State<GameScreen>>,
    time: Res<Time>,
    title: Res<Title>,
    mut prompts: Query<(&mut Visibility, &mut TextColor), With<TitlePrompt>>,
) {
    let waiting = *screen.get() == GameScreen::MainMenu && title.stage == TitleStage::Waiting;
    let phase = time.elapsed_secs() * std::f32::consts::TAU / PROMPT_BLINK_S;
    let alpha = 0.25 + 0.75 * (0.5 + 0.5 * phase.cos());
    for (mut prompt, mut color) in &mut prompts {
        prompt.set_if_neq(if waiting {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        color.0 = DESCRIPTION_COLOR.with_alpha(alpha);
    }
}
