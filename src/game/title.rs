//! The scene the main menu stands over, laid over the chapter's skyline: the
//! morning light, and the hero sitting on a rooftop's edge, looking far off.
//! All of it is pixel art on the skyline's own grid (`GRID_ROWS` to the
//! frame's height): the light, the fog and the snow are painted by
//! `shaders/title.wgsl` on a node covering the window, a pixel at a time and
//! dithered; on it stand the rooftop, built from Chapter 1's concrete, and the
//! hero's own `sit` sheet. It lies under every other node, and stays up under
//! the settings and controls the main menu opens.
//!
//! The game opens on the scene alone with a slowly blinking prompt to press
//! Confirm (Enter, or its pad button); then the menu's buttons ease in.
//! Begin has him slip off the roof: the menu fades, he drops out of sight,
//! the screen goes dark, and the run opens with him falling into its first
//! room.

use super::*;
use crate::game::{
    controls::{ControlBindings, GameAction},
    fonts::FontRole,
    menus::{MenuButton, MenuRoot, RowLabel},
    ui_style::{TEXT_BODY, load_pixel_art},
};
use bevy::{
    render::render_resource::{AsBindGroup, BlendState, RenderPipelineDescriptor},
    shader::ShaderRef,
    text::FontSize,
    ui_render::{UiMaterialPlugin, ui_material::UiMaterialKey},
};

pub(super) const SHADER_PATH: &str = "shaders/title.wgsl";
/// How long after the press the menu starts to come up.
const WAKING_S: f32 = 0.25;
/// How long each piece of the menu takes to ease in, how far behind the
/// one above it each row starts, and how far it slides in from the right.
const ENTRANCE_S: f32 = 0.6;
const ENTRANCE_STAGGER_S: f32 = 0.07;
const ENTRANCE_SLIDE_PX: f32 = 36.0;
/// How long one slow blink of the prompt takes, in seconds.
const PROMPT_BLINK_S: f32 = 2.6;
/// How long the menu takes to fade once Begin is pressed.
const LEAP_FADE_S: f32 = 0.3;
/// How long after Begin his feet leave the roof: he gets up off the edge
/// (`STAND_UP_*`), sinks into the jump's crouch, and springs on its launch.
const TAKE_OFF_S: f32 = STAND_UP_FRAMES as f32 / STAND_UP_FPS + 0.04;
/// When, after Begin, the screen starts to go dark, and when it is: as he
/// drops out of the bottom of the frame.
const DARK_FROM_S: f32 = TAKE_OFF_S + 0.55;
const DARK_BY_S: f32 = TAKE_OFF_S + 0.8;
/// How long after Begin the run opens, the hero still falling into it.
const LEAP_S: f32 = TAKE_OFF_S + 0.85;

/// The scene's pixel grid: the skyline's (24 px to the H, 11.25 H to the
/// frame's height), so the hero, the roof and the light are drawn in pixels
/// of one size with the city behind them. Places on the grid are counted from
/// the 16:9 frame's top left.
const GRID_ROWS: f32 = 270.0;
/// The top of the roof he sits on, and its edge.
const ROOF_TOP: f32 = 178.0;
const ROOF_EDGE: f32 = 118.0;
/// How many grid pixels a pixel of Chapter 1's concrete covers: one, as the
/// hero's and the skyline's do, so every pixel on the screen is the same size.
const CONCRETE_SCALE: f32 = 1.0;
/// The concrete's sheets (`art/ruins/tiles.py`): the face of a wall, the top
/// of a floor, a platform's right side and the growth on it. The floor's lip
/// is its top row; its first `FLOOR_LIP_PX` rows are the slab laid on the wall.
const WALL_IMAGE: &str = "surfaces/textures/ruins/wall.png";
const FLOOR_IMAGE: &str = "surfaces/textures/ruins/floor.png";
const SIDE_IMAGE: &str = "surfaces/textures/ruins/side_right.png";
const TUFTS_IMAGE: &str = "surfaces/textures/ruins/tufts.png";
const FLOOR_LIP_PX: f32 = 16.0;
const SIDE_PX: f32 = 16.0;
const TUFT_PX: f32 = 32.0;
/// The hero's sheets: sitting (`art/hero/q_moves.py`'s `sit`), getting up
/// off the edge into a crouch (`stand_up`), then the game's own jump, rise
/// and fall. In a sitting frame the edge he sits on is at column
/// `SEAT_EDGE_PX` and the roof's top at row `SEAT_ROOF_PX`; standing up, he
/// ends `ON_ROOF_PX` from there, his feet on the roof as the game's sheets
/// stand them on the floor.
const SIT_IMAGE: &str = "player/sheets/sit.png";
const SIT_FRAMES: u32 = 64;
const SIT_FPS: f32 = 24.0;
const STAND_UP_IMAGE: &str = "player/sheets/stand_up.png";
const STAND_UP_FRAMES: u32 = 27;
const STAND_UP_FPS: f32 = 24.0;
const JUMP_IMAGE: &str = "player/sheets/jump.png";
const JUMP_FRAMES: u32 = 12;
const JUMP_FPS: f32 = 48.0;
const RISE_IMAGE: &str = "player/sheets/ascend.png";
const RISE_FRAMES: u32 = 16;
const RISE_FPS: f32 = 24.0;
const FALL_IMAGE: &str = "player/sheets/descend.png";
const FALL_FRAMES: u32 = 16;
const FALL_FPS: f32 = 24.0;
const HERO_CELL_PX: u32 = 128;
const SEAT_EDGE_PX: f32 = 74.0;
const SEAT_ROOF_PX: f32 = 108.0;
const ON_ROOF_PX: Vec2 = Vec2::new(-2.0, -20.0);
/// The hop off the roof, in grid pixels (24 to the H) and seconds: a small
/// one, forward and up, under the player's gravity (32 H/s²), so he clears
/// the edge and drops past it.
const HOP_SPEED: Vec2 = Vec2::new(70.0, 166.0);
const FALL_GRAVITY: f32 = 768.0;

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
    /// A button was pressed: the menu comes up.
    Waking,
    /// The menu is up. Coming back to the main menu later finds it so.
    Awake,
    /// Begin was pressed: the hero leaps off the roof, and the run opens.
    Leaping,
}

#[derive(Resource, Default)]
pub(super) struct Title {
    pub(super) stage: TitleStage,
    /// When the press came, on the clock the shaders read.
    woke_at_s: f32,
    /// When the menu started to come up, if it eases in.
    awoke_at_s: Option<f32>,
    /// When Begin had him get up and leap, and when the run it opened came
    /// up, the dark still over it.
    leapt_at_s: f32,
    opened_at_s: Option<f32>,
}

impl Title {
    pub(super) fn wake(&mut self, time: &Time) {
        self.stage = TitleStage::Waking;
        self.woke_at_s = time.elapsed_secs_wrapped();
    }

    /// Begin: he gets up and hops off the roof, and the run opens once he has
    /// fallen out of sight.
    pub(super) fn leap(&mut self, time: &Time) {
        self.stage = TitleStage::Leaping;
        self.leapt_at_s = time.elapsed_secs_wrapped();
    }
}

/// Whether the menus take input: anywhere but on the opening screen before
/// its buttons are up, or once Begin has him leaping.
pub(super) fn menu_is_up(screen: Res<State<GameScreen>>, title: Res<Title>) -> bool {
    *screen.get() != GameScreen::MainMenu || title.stage == TitleStage::Awake
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct TitleMaterial {
    /// x: when a button woke the screen, on the shaders' clock; y, z and w:
    /// unused.
    #[uniform(0)]
    woke: Vec4,
}

impl UiMaterial for TitleMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    /// Drawn premultiplied, so the morning light and the threads add their light to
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

/// A piece of the scene, laid on its grid by `lay_the_title_scene`.
#[derive(Component, Clone, Copy)]
pub(super) enum ScenePiece {
    /// The building's face, under the floor's slab, up to the edge.
    Wall,
    /// The slab on top, its lip along the roof.
    Floor,
    /// The building's right side, below the slab.
    Side,
    /// Weeds along the roof's top.
    Tufts,
    /// The hero, sitting on the edge or falling from it.
    Hero,
}

/// Black over the whole screen once he has gone, lifting off the room he
/// falls into.
#[derive(Component)]
pub(super) struct TitleDark;

/// Far ahead of the shaders' clock, which wraps round within the hour.
const NEVER_WOKEN_S: f32 = 1.0e6;

pub(super) fn spawn_the_title(
    mut commands: Commands,
    mut materials: ResMut<Assets<TitleMaterial>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    asset_server: Res<AssetServer>,
) {
    let tiled = |path: &'static str, tile_x: bool, tile_y: bool| {
        ImageNode::new(load_pixel_art(&asset_server, path)).with_mode(NodeImageMode::Tiled {
            tile_x,
            tile_y,
            stretch_value: 1.0,
        })
    };
    let absolute = || Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    let hero_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(HERO_CELL_PX),
        SIT_FRAMES,
        1,
        None,
        None,
    ));
    let pieces = [
        (tiled(WALL_IMAGE, true, true), ScenePiece::Wall),
        (tiled(FLOOR_IMAGE, true, false), ScenePiece::Floor),
        (tiled(SIDE_IMAGE, false, true), ScenePiece::Side),
        (tiled(TUFTS_IMAGE, true, false), ScenePiece::Tufts),
        (
            ImageNode::from_atlas_image(
                load_pixel_art(&asset_server, SIT_IMAGE),
                TextureAtlas::from(hero_layout),
            ),
            ScenePiece::Hero,
        ),
    ];
    let backdrop = commands.spawn((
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
    let backdrop = backdrop.id();
    for (image, piece) in pieces {
        commands.spawn((
            image,
            absolute(),
            Pickable::IGNORE,
            piece,
            ChildOf(backdrop),
        ));
    }
    commands.spawn((
        Node {
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..absolute()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(i32::MAX),
        Pickable::IGNORE,
        TitleDark,
    ));
    commands.spawn((
        Text::new("PRESS ENTER"),
        TextFont {
            font_size: FontSize::Px(30.0),
            ..default()
        },
        TextLayout::justify(Justify::Center),
        TextColor(TEXT_BODY),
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

/// Confirm (Enter, or its pad button) wakes the waiting screen.
pub(super) fn wake_the_title(
    screen: Res<State<GameScreen>>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<ControlBindings>,
    mut title: ResMut<Title>,
) {
    if *screen.get() != GameScreen::MainMenu {
        return;
    }
    match title.stage {
        TitleStage::Waiting => {
            if bindings.just_pressed(GameAction::Confirm, &keys) {
                title.wake(&time);
            }
        }
        TitleStage::Waking => {
            let now = time.elapsed_secs_wrapped();
            let elapsed = now - title.woke_at_s;
            if elapsed >= WAKING_S {
                title.stage = TitleStage::Awake;
                title.awoke_at_s = Some(now);
            }
        }
        TitleStage::Awake | TitleStage::Leaping => {}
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
        save.slot(),
    ));
    session.falling_in = true;
    title.opened_at_s = Some(time.elapsed_secs_wrapped());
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
            if let Some(mut material) = materials.get_mut(&material.0) {
                material.woke.x = woke;
            }
        }
    }
}

/// Lays the rooftop and the hero on the scene's pixel grid, fitted to the
/// 16:9 frame inside the window; plays his sitting loop, has him get up, hop
/// off the edge and fall out of the frame once Begin is pressed, and darkens
/// the screen after him.
pub(super) fn lay_the_title_scene(
    time: Res<Time>,
    title: Res<Title>,
    asset_server: Res<AssetServer>,
    mut sheets: Local<Option<[Handle<Image>; 5]>>,
    backdrops: Query<&ComputedNode, With<TitleBackdrop>>,
    mut pieces: Query<(&ScenePiece, &mut Node, &mut ImageNode)>,
) {
    let Some(computed) = backdrops.iter().next() else {
        return;
    };
    let size = computed.size() * computed.inverse_scale_factor();
    if size.y <= 0.0 {
        return;
    }
    let frame = Vec2::new(size.x.min(size.y * 16.0 / 9.0), 0.0);
    let frame = Vec2::new(frame.x, frame.x * 9.0 / 16.0);
    let origin = (size - frame) / 2.0;
    // One pixel of the grid, in the window's logical pixels.
    let unit = frame.y / GRID_ROWS;
    let concrete = unit * CONCRETE_SCALE;
    let roof = origin.y + ROOF_TOP * unit;
    let edge = origin.x + ROOF_EDGE * unit;
    let below_slab = roof + FLOOR_LIP_PX * concrete;

    let leapt = match title.stage {
        TitleStage::Leaping => Some(time.elapsed_secs_wrapped() - title.leapt_at_s),
        _ => None,
    };
    let [sit, stand_up, jump, rise, fall] = &*sheets.get_or_insert_with(|| {
        [
            SIT_IMAGE,
            STAND_UP_IMAGE,
            JUMP_IMAGE,
            RISE_IMAGE,
            FALL_IMAGE,
        ]
        .map(|path| load_pixel_art(&asset_server, path))
    });
    // Where he stands from the seat's cell, in grid pixels, and which sheet
    // plays from what time: seated, getting up, then the hop's take-off,
    // rise and fall, off the edge and out of the frame.
    let (offset, (sheet, frames, fps, clock, looped)) = match leapt {
        None => (
            Vec2::ZERO,
            (sit, SIT_FRAMES, SIT_FPS, time.elapsed_secs(), true),
        ),
        Some(leapt) if leapt < STAND_UP_FRAMES as f32 / STAND_UP_FPS => (
            Vec2::ZERO,
            (stand_up, STAND_UP_FRAMES, STAND_UP_FPS, leapt, false),
        ),
        Some(leapt) => {
            let hop = leapt - STAND_UP_FRAMES as f32 / STAND_UP_FPS;
            let flight = (leapt - TAKE_OFF_S).max(0.0);
            let moved = Vec2::new(
                HOP_SPEED.x * flight,
                -HOP_SPEED.y * flight + 0.5 * FALL_GRAVITY * flight * flight,
            );
            let rising = flight < HOP_SPEED.y / FALL_GRAVITY;
            let clip = if hop < JUMP_FRAMES as f32 / JUMP_FPS {
                (jump, JUMP_FRAMES, JUMP_FPS, hop, false)
            } else if rising {
                (rise, RISE_FRAMES, RISE_FPS, hop, true)
            } else {
                (fall, FALL_FRAMES, FALL_FPS, flight, true)
            };
            (ON_ROOF_PX + moved, clip)
        }
    };

    for (piece, mut node, mut image) in &mut pieces {
        let (left, top, width, height) = match piece {
            ScenePiece::Wall => (0.0, below_slab, edge, size.y - below_slab),
            ScenePiece::Floor => (0.0, roof, edge, FLOOR_LIP_PX * concrete),
            ScenePiece::Side => (
                edge - SIDE_PX * concrete,
                below_slab,
                SIDE_PX * concrete,
                size.y - below_slab,
            ),
            ScenePiece::Tufts => (
                0.0,
                roof - TUFT_PX * concrete,
                edge - TUFT_PX * concrete,
                TUFT_PX * concrete,
            ),
            ScenePiece::Hero => {
                let cell = HERO_CELL_PX as f32 * unit;
                (
                    edge - (SEAT_EDGE_PX - offset.x) * unit,
                    roof - (SEAT_ROOF_PX - offset.y) * unit,
                    cell,
                    cell,
                )
            }
        };
        node.left = px(left);
        node.top = px(top);
        node.width = px(width);
        node.height = px(height);
        match piece {
            ScenePiece::Hero => {
                if image.image != *sheet {
                    image.image = sheet.clone();
                }
                let frame = u32::try_from((clock * fps).floor() as i64).unwrap_or(0);
                let index = if looped {
                    frame % frames
                } else {
                    frame.min(frames - 1)
                } as usize;
                if let Some(atlas) = image.texture_atlas.as_mut()
                    && atlas.index != index
                {
                    atlas.index = index;
                }
            }
            _ => {
                if let NodeImageMode::Tiled { stretch_value, .. } = &mut image.image_mode {
                    *stretch_value = concrete;
                }
            }
        }
    }
}

/// Darkens the screen as he drops out of the main menu's frame, and lifts
/// the dark off the run it opened over `fall_in_veil_s`.
pub(super) fn darken_after_the_leap(
    screen: Res<State<GameScreen>>,
    time: Res<Time>,
    mut title: ResMut<Title>,
    data: Res<GameData>,
    mut dark: Query<&mut BackgroundColor, With<TitleDark>>,
) {
    let now = time.elapsed_secs_wrapped();
    let veil_s = data.gameplay.room_flow.room_intro.fall_in_veil_s;
    let darkness = match (*screen.get(), title.opened_at_s) {
        (GameScreen::MainMenu, None) if title.stage == TitleStage::Leaping => {
            ((now - title.leapt_at_s - DARK_FROM_S) / (DARK_BY_S - DARK_FROM_S)).clamp(0.0, 1.0)
        }
        (_, Some(opened_at_s)) if now - opened_at_s < veil_s => {
            1.0 - ((now - opened_at_s) / veil_s).max(0.0)
        }
        (_, Some(_)) => {
            title.opened_at_s = None;
            0.0
        }
        _ => 0.0,
    };
    for mut veil in &mut dark {
        veil.0 = Color::BLACK.with_alpha(darkness);
    }
}

/// Blinks the prompt, slowly, while the opening screen waits, naming Confirm's
/// key or, once a pad was touched, its button.
pub(super) fn blink_the_prompt(
    screen: Res<State<GameScreen>>,
    time: Res<Time>,
    title: Res<Title>,
    bindings: Res<ControlBindings>,
    mut prompts: Query<(&mut Visibility, &mut TextColor, &mut Text), With<TitlePrompt>>,
) {
    let label = format!("PRESS {}", bindings.primary_label(GameAction::Confirm));
    let waiting = *screen.get() == GameScreen::MainMenu && title.stage == TitleStage::Waiting;
    let phase = time.elapsed_secs() * std::f32::consts::TAU / PROMPT_BLINK_S;
    let alpha = 0.25 + 0.75 * (0.5 + 0.5 * phase.cos());
    for (mut prompt, mut color, mut text) in &mut prompts {
        if text.0 != label {
            text.0.clone_from(&label);
        }
        prompt.set_if_neq(if waiting {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        color.0 = TEXT_BODY.with_alpha(alpha);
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

/// Eases the main menu in after the opening press (run on the main menu only): the title, then each row a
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
    (buttons, labels): (Query<&MenuButton>, Query<(), With<RowLabel>>),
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
