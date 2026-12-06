//! The scene the main menu stands over, laid over the chapter's skyline: the
//! aurora, and the hero sitting on a rooftop's edge, looking far off. It is
//! painted whole by `shaders/title.wgsl` on a node covering the window,
//! under every other node, and stays up under the settings and controls the
//! main menu opens.
//!
//! The game opens on the scene alone, the hero bare-faced, with a slowly
//! blinking prompt to press a button. A press has him take up his mask and
//! put it on, as in the Hub, and once it is on the menu's buttons ease in.
//! Begin has him leap off the roof: the menu fades, he drops out of sight,
//! the screen goes dark, and the run opens with him falling into its first
//! room.

use super::*;
use crate::game::{
    fonts::FontRole,
    menus::{CornerLabel, MenuButton, MenuRoot},
    ui_style::DESCRIPTION_COLOR,
};
use bevy::{
    input::gamepad::Gamepad,
    render::render_resource::{AsBindGroup, BlendState, RenderPipelineDescriptor},
    shader::ShaderRef,
    text::FontSize,
    ui_render::{UiMaterialPlugin, ui_material::UiMaterialKey},
};

pub(super) const SHADER_PATH: &str = "shaders/title.wgsl";
/// How long after the press the mask meets his face, in seconds: the shader
/// times the hand's reach and the eye catching by it.
const MASK_ON_S: f32 = 0.95;
/// How long after the press the menu starts to come up.
const WAKING_S: f32 = 1.55;
/// How long each piece of the menu takes to ease in, how far behind the
/// one above it each row starts, and how far it slides in from the right.
const ENTRANCE_S: f32 = 0.6;
const ENTRANCE_STAGGER_S: f32 = 0.07;
const ENTRANCE_SLIDE_PX: f32 = 36.0;
/// How long one slow blink of the prompt takes, in seconds.
const PROMPT_BLINK_S: f32 = 2.6;
/// How long after Begin the run opens: he pushes off, drops out of sight,
/// and the screen goes dark (the shader times each).
const LEAP_S: f32 = 1.6;
/// How long the menu takes to fade once Begin is pressed.
const LEAP_FADE_S: f32 = 0.3;
/// How long after Begin his feet leave the roof.
const TAKE_OFF_S: f32 = 0.42;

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
    /// A button was pressed: the hero puts his mask on.
    Waking,
    /// The menu is up. Coming back to the main menu later finds it so.
    Awake,
    /// Begin was pressed: the hero leaps off the roof, and the run opens.
    Leaping,
}

/// The mask going on over the main menu, for its sounds to follow.
#[derive(Message, Clone, Copy)]
pub(crate) enum TitleMoment {
    /// Taken up, `on_face_s` before it meets the face.
    TakenUp { on_face_s: f32 },
    /// Meeting the face.
    On,
    /// The menu up.
    Settled,
    /// His feet leaving the roof, Begin pressed.
    Leapt,
}

#[derive(Resource, Default)]
pub(super) struct Title {
    pub(super) stage: TitleStage,
    /// When the press came, on the clock the shaders read.
    woke_at_s: f32,
    /// The mask has met his face, and been heard to.
    pub(super) mask_on: bool,
    /// When the menu started to come up, if it eases in.
    awoke_at_s: Option<f32>,
    /// When Begin had him leap, and whether his feet have left the roof.
    leapt_at_s: f32,
    took_off: bool,
}

impl Title {
    pub(super) fn wake(&mut self, time: &Time) {
        self.stage = TitleStage::Waking;
        self.woke_at_s = time.elapsed_secs_wrapped();
        self.mask_on = false;
    }

    /// Begin: he leaps off the roof, and the run opens once he is gone.
    pub(super) fn leap(&mut self, time: &Time) {
        self.stage = TitleStage::Leaping;
        self.leapt_at_s = time.elapsed_secs_wrapped();
        self.took_off = false;
    }
}

/// Whether the menus take input: anywhere but on the opening screen before
/// its buttons are up, or once Begin has him leaping.
pub(super) fn menu_is_up(screen: Res<State<GameScreen>>, title: Res<Title>) -> bool {
    *screen.get() != GameScreen::MainMenu || title.stage == TitleStage::Awake
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct TitleMaterial {
    /// x: when a button woke the screen, on the shaders' clock; y: how long
    /// after that the mask meets his face; z: when Begin had him leap; w: how
    /// long after that the screen is dark.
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

/// Far ahead of the shaders' clock, which wraps round within the hour: the
/// mask stays in his lap until a press.
const NEVER_WOKEN_S: f32 = 1.0e6;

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
            woke: Vec4::new(NEVER_WOKEN_S, MASK_ON_S, NEVER_WOKEN_S, LEAP_S),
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
    mut moments: MessageWriter<TitleMoment>,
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
                moments.write(TitleMoment::TakenUp {
                    on_face_s: MASK_ON_S,
                });
            }
        }
        TitleStage::Waking => {
            let now = time.elapsed_secs_wrapped();
            let elapsed = now - title.woke_at_s;
            if !title.mask_on && elapsed >= MASK_ON_S {
                title.mask_on = true;
                moments.write(TitleMoment::On);
            }
            if elapsed >= WAKING_S {
                title.stage = TitleStage::Awake;
                title.awoke_at_s = Some(now);
                moments.write(TitleMoment::Settled);
            }
        }
        TitleStage::Awake => {}
        TitleStage::Leaping => {
            if !title.took_off && time.elapsed_secs_wrapped() - title.leapt_at_s >= TAKE_OFF_S {
                title.took_off = true;
                moments.write(TitleMoment::Leapt);
            }
        }
    }
}

/// Once he has dropped out of sight and the screen is dark, opens the run
/// Begin asked for, the hero falling into its first room. The screen stays
/// dark until the run is up; leaving the main menu puts the leap by, so the
/// menu finds him back on the roof.
pub(super) fn land_the_leap(
    mut title: ResMut<Title>,
    time: Res<Time>,
    screen: Res<State<GameScreen>>,
    mut next_screen: ResMut<NextState<GameScreen>>,
    mut session: ResMut<RunSession>,
    (data, start_room, save): (Res<GameData>, Res<StartRoom>, Res<PlayerSave>),
    mut random: ResMut<RandomState>,
) {
    if title.stage != TitleStage::Leaping {
        return;
    }
    if *screen.get() != GameScreen::MainMenu {
        title.stage = TitleStage::Awake;
        return;
    }
    if time.elapsed_secs_wrapped() - title.leapt_at_s < LEAP_S || session.falling_in {
        return;
    }
    next_screen.set(screens::reset_run(
        &mut session,
        &data,
        *start_room,
        &mut random,
        &save.slot().bought,
    ));
    session.falling_in = true;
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
                TitleStage::Waking | TitleStage::Awake | TitleStage::Leaping => title.woke_at_s,
            };
            let leapt = match title.stage {
                TitleStage::Leaping => title.leapt_at_s,
                _ => NEVER_WOKEN_S,
            };
            if let Some(mut material) = materials.get_mut(&material.0) {
                material.woke.x = woke;
                material.woke.z = leapt;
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

/// The colours a piece of the main menu was laid with, which its entrance
/// fades in to.
#[derive(Component, Clone, Copy)]
pub(super) struct LaidColors {
    background: Option<Color>,
    border: Option<BorderColor>,
    text: Option<Color>,
    shadow: Option<Color>,
}

type MenuPiece<'a> = (
    Option<&'a mut BackgroundColor>,
    Option<&'a mut BorderColor>,
    Option<&'a mut TextColor>,
    Option<&'a mut TextShadow>,
    Option<&'a mut Outline>,
    &'a mut UiTransform,
    Option<&'a LaidColors>,
);

/// Eases the main menu in once the mask is on (run on the main menu only): the title, then each row a
/// beat after the one above, fading up and sliding a little way in from the
/// right. Begin fades it all out again as he leaps. A button's own colours
/// and words are dressed on each frame by `menus::highlight_menu_buttons`, so
/// they are faded from where that left them; every other piece from the colours it
/// was laid with.
pub(super) fn ease_the_menu_in(
    mut commands: Commands,
    time: Res<Time>,
    title: Res<Title>,
    roots: Query<Entity, With<MenuRoot>>,
    children: Query<&Children>,
    (buttons, labels): (Query<&MenuButton>, Query<(), With<CornerLabel>>),
    mut pieces: Query<MenuPiece>,
) {
    let now = time.elapsed_secs_wrapped();
    let leaving = match title.stage {
        TitleStage::Leaping => ((now - title.leapt_at_s) / LEAP_FADE_S).clamp(0.0, 1.0),
        _ => 0.0,
    };
    // Leaving, it is all in, and fading.
    let elapsed = match title.awoke_at_s {
        _ if leaving > 0.0 => ENTRANCE_S * 1.0e3,
        Some(awoke_at_s) => now - awoke_at_s,
        None => return,
    };
    // A last frame or two at full strength lays every colour back as it was.
    if elapsed > ENTRANCE_S + 0.6 && leaving == 0.0 {
        return;
    }
    let progress = |delay: f32| {
        let linear = ((elapsed - delay) / ENTRANCE_S).clamp(0.0, 1.0);
        (1.0 - (1.0 - linear).powi(3)) * (1.0 - leaving)
    };
    let faded = |color: Color, by: f32| color.with_alpha(color.alpha() * by);
    for root in &roots {
        // Each piece with the progress of what it belongs to: its row, or
        // the title.
        let mut stack = vec![(root, progress(0.0), false)];
        while let Some((entity, inherited, in_row)) = stack.pop() {
            let row = buttons.get(entity).ok();
            let shown = row.map_or(inherited, |row| {
                progress(ENTRANCE_STAGGER_S * (row.index + 1) as f32)
            });
            if let Ok((background, border, text, shadow, outline, mut transform, laid)) =
                pieces.get_mut(entity)
            {
                let laid = laid.copied().unwrap_or_else(|| {
                    let laid = LaidColors {
                        background: background.as_ref().map(|color| color.0),
                        border: border.as_deref().copied(),
                        text: text.as_ref().map(|color| color.0),
                        shadow: shadow.as_ref().map(|shadow| shadow.color),
                    };
                    commands.entity(entity).insert(laid);
                    laid
                });
                if let Some(mut background) = background {
                    let from = if row.is_some() {
                        background.0
                    } else {
                        laid.background.unwrap_or(background.0)
                    };
                    background.0 = faded(from, shown);
                }
                if let Some(mut border) = border {
                    let from = if row.is_some() {
                        *border
                    } else {
                        laid.border.unwrap_or(*border)
                    };
                    *border = BorderColor {
                        top: faded(from.top, shown),
                        right: faded(from.right, shown),
                        bottom: faded(from.bottom, shown),
                        left: faded(from.left, shown),
                    };
                }
                if let (Some(mut text), Some(laid_text)) = (text, laid.text) {
                    // A main menu button's words are dressed each frame too.
                    let from = if labels.contains(entity) {
                        text.0
                    } else {
                        laid_text
                    };
                    text.0 = faded(from, shown);
                }
                // The words' shadows go with them, or they would stay behind
                // as dark words.
                if let (Some(mut shadow), Some(from)) = (shadow, laid.shadow) {
                    shadow.color = faded(from, shown);
                }
                if let (Some(mut outline), Some(_)) = (outline, row) {
                    outline.color = faded(outline.color, shown);
                }
                // The rows slide, and the title, which is the one text
                // outside them.
                if row.is_some() || (!in_row && laid.text.is_some()) {
                    transform.translation.x = Val::Px(ENTRANCE_SLIDE_PX * (1.0 - shown));
                }
            }
            for child in children.get(entity).into_iter().flatten() {
                stack.push((*child, shown, in_row || row.is_some()));
            }
        }
    }
}
