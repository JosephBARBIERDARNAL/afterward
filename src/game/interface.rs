use super::*;
use crate::game::{
    marks::{LevelTicks, Marks},
    save::PlayerSave,
    ui_motion::UiOpacity,
    ui_style::{ACCENT, BORDER, CAPTION_PX, DANGER, HEADING_PX, TEXT, TEXT_MUTED, load_pixel_art},
};
use bevy::{
    camera::{RenderTarget, Viewport},
    text::FontSize,
    window::{Monitor, PrimaryMonitor, PrimaryWindow, WindowPosition},
};

/// The health bar's frame, nine-sliced around the fill: its outer
/// `HEALTH_FRAME_BORDER_PX` image pixels are the frame, drawn
/// `HEALTH_FRAME_SCALE` times larger.
const HEALTH_FRAME_IMAGE: &str = "ui/health_frame.png";
const HEALTH_FRAME_BORDER_PX: f32 = 3.0;
const HEALTH_FRAME_SCALE: f32 = 2.0;

pub(super) fn spawn_interface(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    data: Res<GameData>,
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
        BackgroundColor(Color::NONE),
        Visibility::Hidden,
        MenuBackdrop,
        Pickable::IGNORE,
    ));

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        Visibility::Hidden,
        RoomTransitionOverlay,
        Pickable::IGNORE,
    ));

    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextLayout::justify(Justify::Center),
                TextColor(Color::WHITE),
                ScreenLabel,
            ));
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                top: px(20),
                width: px(320),
                height: px(24),
                ..default()
            },
            ImageNode::new(load_pixel_art(&asset_server, HEALTH_FRAME_IMAGE)).with_mode(
                NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(HEALTH_FRAME_BORDER_PX),
                    max_corner_scale: HEALTH_FRAME_SCALE,
                    ..default()
                }),
            ),
            HealthBarFrame,
            Pickable::IGNORE,
        ))
        .with_children(|parent| {
            // The trough inside the frame. UI images draw inside their node's
            // padding, so the fill gets its own inset node instead.
            let inset = px(HEALTH_FRAME_BORDER_PX * HEALTH_FRAME_SCALE);
            parent
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: inset,
                    right: inset,
                    top: inset,
                    bottom: inset,
                    ..default()
                })
                .with_children(|trough| {
                    // What a hit took, lingering behind the fill a moment
                    // before it drains away.
                    trough.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(HEALTH_GHOST),
                        HealthGhost,
                    ));
                    trough.spawn((
                        Node {
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(HEALTH_COLOR),
                        HealthFill,
                    ));
                });
            // The health readout, beside the bar. Text draws at the top of
            // its own node, so a full-height parent centers it.
            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(100),
                        height: percent(100),
                        margin: UiRect::left(px(10)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(CAPTION_PX),
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    TextShadow {
                        offset: Vec2::ONE,
                        color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                    },
                    HealthText,
                ));
        });

    // The dust the hero holds, under the health bar, a framed segment for
    // each unit held this run (the rest stay hidden), shown through a run
    // (the Hub has no use for it).
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                top: px(48),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(DUST_SEGMENT_GAP_PX),
                ..default()
            },
            Visibility::Hidden,
            DustBarFrame,
            Pickable::IGNORE,
        ))
        .with_children(|parent| {
            let inset = px(HEALTH_FRAME_BORDER_PX * HEALTH_FRAME_SCALE);
            for unit in 0..data.gameplay.dust.units.most {
                parent
                    .spawn((
                        Node {
                            width: px(DUST_SEGMENT_PX),
                            height: px(20),
                            ..default()
                        },
                        ImageNode::new(load_pixel_art(&asset_server, HEALTH_FRAME_IMAGE))
                            .with_mode(NodeImageMode::Sliced(TextureSlicer {
                                border: BorderRect::all(HEALTH_FRAME_BORDER_PX),
                                max_corner_scale: HEALTH_FRAME_SCALE,
                                ..default()
                            })),
                        DustSegment(unit),
                        Pickable::IGNORE,
                    ))
                    .with_children(|segment| {
                        segment
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: inset,
                                    right: inset,
                                    top: inset,
                                    bottom: inset,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_child((
                                Node {
                                    width: percent(0),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(DUST_COLOR),
                                DustFill(unit),
                            ));
                    });
            }
        });

    // The weapon the run holds and what each move holds, under the dust.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(26),
                top: px(76),
                column_gap: px(10),
                ..default()
            },
            Visibility::Hidden,
            HeldMoves,
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Marks::default(),
                HeldMark::Weapon,
                // Set apart from the moves.
                Node {
                    margin: UiRect::right(px(8)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            for slot in MoveSlot::ALL {
                row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(3),
                        ..default()
                    },
                    HeldMove(slot),
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    column.spawn((Marks::default(), HeldMark::Move(slot), Pickable::IGNORE));
                    column.spawn((LevelTicks::default(), HeldLevel(slot), Pickable::IGNORE));
                });
            }
        });

    // The test room says how to look over the bonuses it hands out; a
    // room of the run says nothing here (the pips below count it).
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            top: px(22),
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::WHITE),
        TextShadow {
            offset: Vec2::ONE,
            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
        },
        RoomCounter,
        Pickable::IGNORE,
    ));

    // How far into its chapter the run is: a pip a room, the boss's last.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            top: px(26),
            column_gap: px(PIP_GAP_PX),
            align_items: AlignItems::Center,
            ..default()
        },
        ChapterPips,
        Pickable::IGNORE,
    ));

    // What the run holds that the merchant sold, at the bottom left: an icon
    // and a count each, shown while any is left.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                bottom: px(20),
                column_gap: px(18),
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            RunSupplies,
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            for held in [Held::Rerolls, Held::Afterlives] {
                row.spawn((
                    Node {
                        column_gap: px(6),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    held,
                    Pickable::IGNORE,
                ))
                .with_children(|group| {
                    group.spawn((
                        Node {
                            width: px(RUN_SUPPLY_ICON_PX),
                            height: px(RUN_SUPPLY_ICON_PX),
                            ..default()
                        },
                        ImageNode::new(load_pixel_art(&asset_server, held.icon())),
                        Pickable::IGNORE,
                    ));
                    group.spawn((
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(HEADING_PX),
                            ..default()
                        },
                        TextColor(TEXT),
                        TextShadow {
                            offset: Vec2::ONE,
                            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                        },
                        HeldCount(held),
                        Pickable::IGNORE,
                    ));
                });
            }
        });

    // The shards in hand, shown under the pips a while after one is earned.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(24),
                top: px(52),
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            },
            UiOpacity(0.0),
            Visibility::Hidden,
            EarnedShards,
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(9.0 * 2.0),
                    height: px(13.0 * 2.0),
                    ..default()
                },
                ImageNode::new(load_pixel_art(&asset_server, SHARD_IMAGE)),
                Pickable::IGNORE,
            ));
            row.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(HEADING_PX),
                    ..default()
                },
                TextColor(SHARD_GOLD),
                TextShadow {
                    offset: Vec2::ONE,
                    color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                },
                UiTransform::default(),
                EarnedShardCount,
                Pickable::IGNORE,
            ));
        });
}

/// The row under the dust bar: the run's weapon, then each move with the
/// kind of dust it holds and its level.
#[derive(Component)]
pub(crate) struct HeldMoves;

/// One move of the row, shown once the run has it.
#[derive(Component)]
pub(super) struct HeldMove(MoveSlot);

/// What a mark of the row stands for.
#[derive(Component, Clone, Copy)]
pub(super) enum HeldMark {
    Weapon,
    Move(MoveSlot),
}

/// The ticks under a move, shown once it holds a kind.
#[derive(Component)]
pub(crate) struct HeldLevel(pub(crate) MoveSlot);

const HELD_MARK_SCALE: f32 = 2.0;
const HELD_TICK_PX: Vec2 = Vec2::new(3.0, 4.0);
/// The tint of a move holding nothing.
const EMPTY_MOVE: Color = Color::srgba(0.541, 0.518, 0.659, 0.8);

/// Lights each move in the colour of the dust it holds. The Hub, where no
/// move holds any and the weapon is named already, shows none of it.
pub(super) fn show_the_moves(
    (screen, session, data): (Res<State<GameScreen>>, Res<RunSession>, Res<GameData>),
    mut rows: Query<&mut Visibility, With<HeldMoves>>,
    mut moves: Query<(&HeldMove, &mut Node)>,
    mut marks: Query<(&HeldMark, &mut Marks)>,
    mut levels: Query<(&HeldLevel, &mut LevelTicks, &mut Visibility), Without<HeldMoves>>,
) {
    let shown = screen.get().shows_the_hud() && session.room_id != RoomConfig::HUB_ID;
    for mut visibility in &mut rows {
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    if !shown {
        return;
    }
    let held = |slot: MoveSlot| {
        session
            .infusion(&data, slot)
            .map(|(kind, level)| (Color::from(data.bonuses.infusions.kinds[kind].color), level))
    };
    for (HeldMove(slot), mut node) in &mut moves {
        let display = if session.has_move(&data, *slot) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (mark, mut marks) in &mut marks {
        marks.set_if_neq(match mark {
            HeldMark::Weapon => {
                Marks::of_weapon(&data, session.held_weapon(&data), HELD_MARK_SCALE)
            }
            HeldMark::Move(slot) => Marks::of_move(
                *slot,
                held(*slot).map_or(EMPTY_MOVE, |(color, _)| color),
                HELD_MARK_SCALE,
            ),
        });
    }
    for (HeldLevel(slot), mut ticks, mut visibility) in &mut levels {
        let held = held(*slot);
        visibility.set_if_neq(if held.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some((color, level)) = held {
            ticks.set_if_neq(LevelTicks {
                held: level.level(),
                gained: 0,
                color,
                tick_px: HELD_TICK_PX,
            });
        }
    }
}

/// The row at the bottom left showing what the run holds of what the
/// merchant sold.
#[derive(Component)]
pub(crate) struct RunSupplies;

/// What of the merchant's the run holds and counts down as it spends it: a
/// group of the row, its icon and its count.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Held {
    Rerolls,
    Afterlives,
}

impl Held {
    /// The merchant's icon of it.
    fn icon(self) -> &'static str {
        match self {
            Self::Rerolls => "ui/shop/reroll.png",
            Self::Afterlives => "ui/shop/afterlife.png",
        }
    }

    /// How many the run has left.
    fn left(self, session: &RunSession) -> u8 {
        match self {
            Self::Rerolls => session.rerolls,
            Self::Afterlives => session.afterlives,
        }
    }
}

/// The count beside one of them.
#[derive(Component)]
pub(crate) struct HeldCount(pub(crate) Held);

/// A held thing's icon (16 px square) drawn at twice its pixels.
const RUN_SUPPLY_ICON_PX: f32 = 32.0;

/// Counts what the run holds of the merchant's at the bottom left, each
/// shown only while some is left, and the row only with the HUD.
pub(super) fn update_run_supplies(
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    mut rows: Query<&mut Visibility, With<RunSupplies>>,
    mut groups: Query<(&Held, &mut Node)>,
    mut counts: Query<(&HeldCount, &mut Text)>,
) {
    for mut visibility in &mut rows {
        visibility.set_if_neq(if screen.get().shows_the_hud() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    for (held, mut node) in &mut groups {
        let display = if held.left(&session) > 0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (count, mut text) in &mut counts {
        let reading = count.0.left(&session).to_string();
        if text.0 != reading {
            text.0 = reading;
        }
    }
}

/// The shards in hand, under the pips: shown only a while after one is
/// earned, its count popping as it ticks up.
#[derive(Component)]
pub(crate) struct EarnedShards;
#[derive(Component)]
pub(super) struct EarnedShardCount;

const SHARD_IMAGE: &str = "ui/shard.png";
const SHARD_GOLD: Color = Color::srgb(0.91, 0.722, 0.29);
/// How long the count shows once a shard is earned, how long it then takes
/// to fade, and how large it pops as it ticks.
const SHARDS_HELD_S: f32 = 2.5;
const SHARDS_FADE_S: f32 = 0.4;
const SHARDS_POP: f32 = 1.15;
const SHARDS_POP_S: f32 = 0.2;

/// Shows the shards in hand when the run earns one, then lets them go.
pub(super) fn show_earned_shards(
    screen: Res<State<GameScreen>>,
    save: Res<PlayerSave>,
    time: Res<Time<Real>>,
    mut rows: Query<(&mut UiOpacity, &mut Visibility), With<EarnedShards>>,
    mut counts: Query<(&mut Text, &mut UiTransform), With<EarnedShardCount>>,
    // The shards last counted, and how long ago one was earned.
    mut seen: Local<(Option<u32>, Option<f32>)>,
) {
    let shards = save.slot().shards;
    let (counted, since) = &mut *seen;
    if counted.is_some_and(|counted| shards > counted) && screen.get().shows_the_hud() {
        *since = Some(0.0);
    }
    *counted = Some(shards);
    let shown_s = since.map(|since| since + time.delta_secs());
    *since = shown_s.filter(|shown_s| *shown_s < SHARDS_HELD_S + SHARDS_FADE_S);
    let opacity = since.map_or(0.0, |shown_s| {
        1.0 - ((shown_s - SHARDS_HELD_S) / SHARDS_FADE_S).clamp(0.0, 1.0)
    });
    for (mut row_opacity, mut visibility) in &mut rows {
        row_opacity.0 = opacity;
        visibility.set_if_neq(if opacity > 0.0 && screen.get().shows_the_hud() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let pop = since.map_or(1.0, |shown_s| {
        1.0 + (SHARDS_POP - 1.0) * (1.0 - (shown_s / SHARDS_POP_S).clamp(0.0, 1.0))
    });
    for (mut text, mut transform) in &mut counts {
        let reading = shards.to_string();
        if text.0 != reading {
            text.0 = reading;
        }
        transform.scale = Vec2::splat(pop);
    }
}

#[derive(Component)]
pub(super) struct MenuBackdrop;

/// How a screen treats the game behind it.
#[derive(Clone, Copy, PartialEq)]
enum Backdrop {
    /// Left as it is: the main menu's scene, the game itself.
    Scene,
    /// Veiled and blurred: the menus and screens that stop the game. Over
    /// the skyline, which is pixel art and stays crisp, veiled alone.
    Muffled,
    /// Veiled lighter and kept sharp: the shop, where the Hub goes on
    /// moving behind the merchant's shelves.
    Dimmed,
}

impl Backdrop {
    fn of(screen: GameScreen) -> Self {
        match screen {
            GameScreen::Paused
            | GameScreen::ConfirmLeave
            | GameScreen::ConfirmRun
            | GameScreen::Settings
            | GameScreen::Controls
            | GameScreen::Saves
            | GameScreen::Dead
            | GameScreen::Complete
            | GameScreen::Bonus
            | GameScreen::Build => Self::Muffled,
            GameScreen::Shop => Self::Dimmed,
            _ => Self::Scene,
        }
    }
}

/// The veil's colour, and how strongly each backdrop lays it.
const VEIL: Color = Color::srgb(0.027, 0.024, 0.051);
const MUFFLED_VEIL_ALPHA: f32 = 0.68;
const MUFFLED_SKYLINE_VEIL_ALPHA: f32 = 0.55;
const DIMMED_VEIL_ALPHA: f32 = 0.7;
/// The blur behind a muffled screen, in pixels at the interface's reference
/// height (`UiScale` does the rest).
const MUFFLED_BLUR_PX: f32 = 6.0;
/// How long a backdrop takes to come in, and to go.
const BACKDROP_IN_S: f32 = 0.18;
const BACKDROP_OUT_S: f32 = 0.12;

/// Lays each screen's backdrop over the game, easing it in and out.
pub(super) fn update_menu_modal(
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    time: Res<Time<Real>>,
    scale: Res<UiScale>,
    mut backdrop: Query<(&mut BackgroundColor, &mut Visibility), With<MenuBackdrop>>,
    mut camera_blur: Query<&mut pause_blur::PauseBlur, With<lighting::UnlitCamera>>,
    // The veil's alpha and the blur's share of its full radius, as shown.
    mut shown: Local<(f32, f32)>,
) {
    let screen = *screen.get();
    let over_the_skyline = settings_return.over_the_skyline(screen);
    let (veil, blur) = match Backdrop::of(screen) {
        Backdrop::Scene => (0.0, 0.0),
        Backdrop::Muffled if over_the_skyline => (MUFFLED_SKYLINE_VEIL_ALPHA, 0.0),
        Backdrop::Muffled => (MUFFLED_VEIL_ALPHA, 1.0),
        Backdrop::Dimmed => (DIMMED_VEIL_ALPHA, 0.0),
    };
    let toward = |from: f32, to: f32, span: f32| {
        let step = time.delta_secs()
            / if to > from {
                BACKDROP_IN_S
            } else {
                BACKDROP_OUT_S
            };
        if to > from {
            (from + step * span).min(to)
        } else {
            (from - step * span).max(to)
        }
    };
    shown.0 = toward(shown.0, veil, MUFFLED_VEIL_ALPHA.max(DIMMED_VEIL_ALPHA));
    shown.1 = toward(shown.1, blur, 1.0);
    for (mut color, mut visibility) in &mut backdrop {
        color.set_if_neq(BackgroundColor(VEIL.with_alpha(shown.0)));
        visibility.set_if_neq(if shown.0 > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    for mut blur in &mut camera_blur {
        (blur.radius_pixels, blur.edges_only) = if shown.1 > 0.0 {
            (MUFFLED_BLUR_PX * scale.0 * shown.1, 0.0)
        } else {
            (0.0, 1.0)
        };
    }
}

/// Opens a `fitted` window (`window.start_mode`) as the largest 16:9 that fits
/// `window.screen_share` of the screen, in its middle.
pub struct FitWindowPlugin;

impl Plugin for FitWindowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fit_the_window);
    }
}

/// Sizes the window once, as soon as the screen it opens on is known.
fn fit_the_window(
    mut fitted: Local<bool>,
    monitors: Query<&Monitor, With<PrimaryMonitor>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    data: Res<GameData>,
) {
    if *fitted {
        return;
    }
    let (Ok(monitor), Ok(mut window)) = (monitors.single(), windows.single_mut()) else {
        return;
    };
    let screen = UVec2::new(monitor.physical_width, monitor.physical_height).as_vec2()
        / monitor.scale_factor as f32
        * data.gameplay.window.screen_share.0;
    let aspect = f32::from(data.gameplay.viewport.aspect_ratio.width)
        / f32::from(data.gameplay.viewport.aspect_ratio.height);
    let size = if screen.x / screen.y > aspect {
        Vec2::new(screen.y * aspect, screen.y)
    } else {
        Vec2::new(screen.x, screen.x / aspect)
    }
    .round();
    window.resolution.set(size.x, size.y);
    window.position = WindowPosition::Centered(MonitorSelection::Primary);
    *fitted = true;
}

/// The cameras drawing the room into its picture: the lit one and the one
/// riding it.
type RoomCameras = Or<(With<RoomCamera>, With<lighting::UnlitCamera>)>;

/// Fits the 16:9 view in the window with bars round it, and sizes the room's
/// picture to it, no taller than `window.max_render_height_px`.
pub(super) fn update_letterbox(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera, With<ScreenCamera>>,
    mut targets: Query<&mut RenderTarget, RoomCameras>,
    mut shown: Query<&mut Sprite, With<PictureShown>>,
    mut picture: ResMut<RoomPicture>,
    mut images: ResMut<Assets<Image>>,
    data: Res<GameData>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };

    let physical = window.physical_size();
    if physical.x == 0 || physical.y == 0 {
        return;
    }
    let aspect = f32::from(data.gameplay.viewport.aspect_ratio.width)
        / f32::from(data.gameplay.viewport.aspect_ratio.height);
    let available_aspect = physical.x as f32 / physical.y as f32;
    let (width, height) = if available_aspect > aspect {
        (physical.y as f32 * aspect, physical.y as f32)
    } else {
        (physical.x as f32, physical.x as f32 / aspect)
    };
    let size = Vec2::new(width, height).round().as_uvec2();
    let position = UVec2::new((physical.x - size.x) / 2, (physical.y - size.y) / 2);
    camera.viewport = Some(Viewport {
        physical_position: position,
        physical_size: size,
        ..default()
    });

    let max_height = data.gameplay.window.max_render_height_px.get() as f32;
    let drawn = (Vec2::new(width, height) * (max_height / height).min(1.0))
        .round()
        .max(Vec2::ONE)
        .as_uvec2();
    // A new picture for a new size: one resized in place is not drawn into
    // again. The old one goes once no camera draws into it.
    if images
        .get(&picture.0)
        .is_some_and(|image| image.size() == drawn)
    {
        return;
    }
    picture.0 = images.add(RoomPicture::image(drawn));
    // Both room cameras at once: the one riding the other never draws a
    // frame into a picture of another size.
    for mut target in &mut targets {
        *target = RenderTarget::from(picture.0.clone());
    }
    for mut sprite in &mut shown {
        sprite.image = picture.0.clone();
    }
}

/// What of the HUD is shown only while a run is being played.
type HudPieces = Or<(With<HealthBarFrame>, With<RoomCounter>, With<ChapterPips>)>;

pub(super) fn update_hud(
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    controls: Res<ControlBindings>,
    mut text_query: Query<&mut Text, With<HealthText>>,
    mut bar_visibility: Query<&mut Visibility, HudPieces>,
    mut counters: Query<&mut Text, (With<RoomCounter>, Without<HealthText>)>,
) {
    for mut text in &mut text_query {
        let reading = format!("{:.0}/{:.0}", session.health, session.max_health);
        if text.0 != reading {
            text.0 = reading;
        }
    }
    for mut text in &mut counters {
        let reading = if session.in_the_test_room() {
            format!(
                "test room: {} for bonuses",
                controls.primary_label(GameAction::ShowBuild)
            )
        } else {
            String::new()
        };
        if text.0 != reading {
            text.0 = reading;
        }
    }
    for mut visibility in &mut bar_visibility {
        visibility.set_if_neq(if screen.get().shows_the_hud() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

/// The health bar's frame, kept apart from the fill and the ghost inside it.
type OnlyHealthBarFrame = (
    With<HealthBarFrame>,
    Without<HealthFill>,
    Without<HealthGhost>,
);

/// Fills the health bar, lets what a hit took linger behind the fill, and
/// pulses the bar in danger when little is left.
pub(super) fn update_health_bar(
    session: Res<RunSession>,
    data: Res<GameData>,
    time: Res<Time<Real>>,
    mut frame_query: Query<&mut Node, OnlyHealthBarFrame>,
    mut fill_query: Query<(&mut Node, &mut BackgroundColor), With<HealthFill>>,
    mut ghost_query: Query<&mut Node, (With<HealthGhost>, Without<HealthFill>)>,
    mut ghost: Local<HealthGhostState>,
) {
    let base_width = 320.0;
    let base_health = data.gameplay.player.max_health;
    let width = if base_health > 0.0 {
        base_width * session.max_health / base_health
    } else {
        base_width
    };
    for mut node in &mut frame_query {
        node.width = px(width);
    }
    let health_fraction = if session.max_health > 0.0 {
        (session.health / session.max_health).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ghost.follow(health_fraction, time.delta_secs());
    let low = health_fraction > 0.0 && health_fraction < LOW_HEALTH_FRACTION;
    let fill_color = if low {
        let pulse = (time.elapsed_secs() * LOW_HEALTH_PULSE_HZ * std::f32::consts::TAU).sin();
        let lit = 1.0 + LOW_HEALTH_PULSE * pulse;
        let danger = DANGER.to_srgba();
        Color::srgb(danger.red * lit, danger.green * lit, danger.blue * lit)
    } else {
        HEALTH_COLOR
    };
    for (mut node, mut color) in &mut fill_query {
        node.width = percent((health_fraction * 100.0).round());
        color.set_if_neq(BackgroundColor(fill_color));
    }
    for mut node in &mut ghost_query {
        node.width = percent(ghost.shown * 100.0);
    }
}

/// The bar of the dust the hero holds, under the health bar.
#[derive(Component)]
pub(crate) struct DustBarFrame;
#[derive(Component)]
pub(super) struct DustFill(u8);
/// The frame of one unit's segment, by its place.
#[derive(Component)]
pub(super) struct DustSegment(u8);

/// The dust's violet, and the light it brims with.
const DUST_COLOR: Color = Color::srgb(0.545, 0.361, 0.965);
/// A unit full, ready to be let go.
const DUST_FULL: Color = Color::srgb(0.69, 0.56, 1.0);
/// How wide each unit's segment is, and the gap between two.
const DUST_SEGMENT_PX: f32 = 76.0;
const DUST_SEGMENT_GAP_PX: f32 = 6.0;
const DUST_BRIMMING: Color = Color::srgb(0.769, 0.659, 1.0);
/// How long the bar flares as dust comes in.
const DUST_FLASH_S: f32 = 0.18;

/// What `update_dust_bar` reads.
#[derive(SystemParam)]
pub(super) struct DustBarResources<'w> {
    screen: Res<'w, State<GameScreen>>,
    session: Res<'w, RunSession>,
    data: Res<'w, GameData>,
    time: Res<'w, Time<Real>>,
}

/// Fills the dust bar to what the hero holds, glowing while they brim, and
/// shows it through a run, the Hub too, where its targets fill it.
pub(super) fn update_dust_bar(
    resources: DustBarResources,
    mut frames: Query<&mut Visibility, With<DustBarFrame>>,
    mut segments: Query<(&DustSegment, &mut Node), Without<DustFill>>,
    mut fills: Query<(&DustFill, &mut Node, &mut BackgroundColor)>,
    mut flash: Local<(f32, f32)>,
) {
    let DustBarResources {
        screen,
        session,
        data,
        time,
    } = resources;
    let unit = data.gameplay.dust.unit.max(1.0);
    // The bar flares white a moment whenever dust comes in.
    let (last, flash_s) = &mut *flash;
    if session.dust > *last + 0.01 {
        *flash_s = DUST_FLASH_S;
    }
    *last = session.dust;
    *flash_s = (*flash_s - time.delta_secs()).max(0.0);
    let flare = 0.7 * *flash_s / DUST_FLASH_S;
    let brimming = session.brimming(&data);
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 4.0).sin();
    // Only the units held this run are shown.
    for (segment, mut node) in &mut segments {
        let display = if segment.0 < session.dust_units {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (fill, mut node, mut color) in &mut fills {
        let held = if fill.0 < session.dust_units {
            ((session.dust - f32::from(fill.0) * unit) / unit).clamp(0.0, 1.0)
        } else {
            0.0
        };
        node.width = percent((held * 100.0).round());
        // A full unit is bright, ready to be let go; brimming, they pulse.
        let shade = if held < 1.0 {
            DUST_COLOR
        } else if brimming {
            DUST_FULL.mix(&DUST_BRIMMING, pulse)
        } else {
            DUST_FULL
        };
        color.set_if_neq(BackgroundColor(shade.mix(&Color::WHITE, flare)));
    }
    let shown = screen.get().shows_the_hud();
    for mut visibility in &mut frames {
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

/// The health bar's red, and what a hit took, lingering behind it.
const HEALTH_COLOR: Color = Color::srgb(0.77, 0.18, 0.26);
const HEALTH_GHOST: Color = Color::srgba(0.925, 0.922, 0.957, 0.6);
/// How long what a hit took lingers, then how long it takes to drain.
const HEALTH_GHOST_HOLD_S: f32 = 0.35;
const HEALTH_GHOST_DRAIN_S: f32 = 0.3;
/// Under this share of health the bar turns to danger and pulses, by this
/// much of its brightness, this many times a second.
const LOW_HEALTH_FRACTION: f32 = 0.3;
const LOW_HEALTH_PULSE: f32 = 0.15;
const LOW_HEALTH_PULSE_HZ: f32 = 1.2;

/// The ghost behind the health bar: the share of health it shows, how long
/// it holds there yet, and how fast it drains once it lets go.
#[derive(Default)]
pub(super) struct HealthGhostState {
    shown: f32,
    holding_s: f32,
    drain_per_s: f32,
}

impl HealthGhostState {
    fn follow(&mut self, health: f32, delta_s: f32) {
        if health >= self.shown {
            // Healing, or a fresh bar: nothing lingers.
            *self = Self {
                shown: health,
                ..default()
            };
            return;
        }
        if self.holding_s <= 0.0 && self.drain_per_s <= 0.0 {
            self.holding_s = HEALTH_GHOST_HOLD_S;
        }
        if self.holding_s > 0.0 {
            self.holding_s -= delta_s;
            if self.holding_s <= 0.0 {
                self.drain_per_s = (self.shown - health) / HEALTH_GHOST_DRAIN_S;
            }
            return;
        }
        self.shown = (self.shown - self.drain_per_s * delta_s).max(health);
        if self.shown <= health {
            self.drain_per_s = 0.0;
        }
    }
}

/// Where each room of the chapter being played stands, by its pip.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RoomPip {
    Cleared,
    Current,
    Ahead,
}

/// The pips' size and the gap between them, and the colours of a pip ahead.
const PIP_PX: f32 = 12.0;
const PIP_GAP_PX: f32 = 8.0;
const PIP_AHEAD: Color = Color::srgb(0.165, 0.153, 0.251);

/// The rooms of the chapter being played, the Hub's and the test room's
/// aside, by where each stands.
fn chapter_progress(session: &RunSession) -> Vec<RoomPip> {
    let place = usize::from(session.room_place());
    let Some(here) = session
        .room_order
        .get(place)
        .filter(|room| room.room_id != RoomConfig::HUB_ID)
    else {
        return Vec::new();
    };
    session
        .room_order
        .iter()
        .enumerate()
        .filter(|(_, room)| {
            room.room_id != RoomConfig::HUB_ID && room.chapter_id == here.chapter_id
        })
        .map(|(at, _)| match at.cmp(&place) {
            std::cmp::Ordering::Less => RoomPip::Cleared,
            std::cmp::Ordering::Equal if session.room_cleared => RoomPip::Cleared,
            std::cmp::Ordering::Equal => RoomPip::Current,
            std::cmp::Ordering::Greater => RoomPip::Ahead,
        })
        .collect()
}

/// Lays a pip for each room of the chapter, and lights them by how far in
/// the run is. The last, the boss's, stands on its corner.
pub(super) fn update_chapter_pips(
    mut commands: Commands,
    session: Res<RunSession>,
    rows: Query<(Entity, Option<&Children>), With<ChapterPips>>,
    mut pips: Query<(&mut RoomPip, &mut BackgroundColor, &mut BorderColor)>,
) {
    let progress = if session.in_the_test_room() {
        Vec::new()
    } else {
        chapter_progress(&session)
    };
    for (row, children) in &rows {
        let laid = children.map_or(0, |children| children.len());
        if laid != progress.len() {
            commands
                .entity(row)
                .despawn_children()
                .with_children(|row| {
                    for at in 0..progress.len() {
                        let boss = at + 1 == progress.len();
                        row.spawn((
                            Node {
                                width: px(PIP_PX),
                                height: px(PIP_PX),
                                border: UiRect::all(px(2)),
                                ..default()
                            },
                            UiTransform::from_rotation(if boss {
                                Rot2::degrees(45.0)
                            } else {
                                Rot2::IDENTITY
                            }),
                            BackgroundColor(PIP_AHEAD),
                            BorderColor::all(BORDER),
                            RoomPip::Ahead,
                            Pickable::IGNORE,
                        ));
                    }
                });
            continue;
        }
        let Some(children) = children else {
            continue;
        };
        for (child, stands) in children.iter().zip(&progress) {
            let Ok((mut pip, mut background, mut border)) = pips.get_mut(child) else {
                continue;
            };
            pip.set_if_neq(*stands);
            let (fill, edge) = match stands {
                RoomPip::Cleared => (TEXT, TEXT),
                RoomPip::Current => (ACCENT, ACCENT),
                RoomPip::Ahead => (PIP_AHEAD, BORDER),
            };
            background.set_if_neq(BackgroundColor(fill));
            border.set_if_neq(BorderColor::all(edge));
        }
    }
}

pub(super) fn update_room_transition_overlay(
    screen: Res<State<GameScreen>>,
    timer: Res<PhaseTimer>,
    data: Res<GameData>,
    session: Res<RunSession>,
    mut overlay: Query<(&mut BackgroundColor, &mut Visibility), With<RoomTransitionOverlay>>,
) {
    // A crossing into another room is made in the dark of its own
    // (`crossing::Iris`), round the smoke; only leaving the run, after its
    // last room, blacks the whole screen out.
    let leads_onward = data.rooms.get(&session.room_id).is_some_and(|_| {
        session
            .next_room_id()
            .is_some_and(|next| data.rooms.contains_key(&next))
    });
    let opacity = match screen.get() {
        GameScreen::Transitioning if !leads_onward => Some(timer.0.fraction()),
        GameScreen::TransitioningOut => Some(1.0 - timer.0.fraction()),
        _ => None,
    };
    for (mut color, mut visibility) in &mut overlay {
        if let Some(opacity) = opacity {
            color.0 = Color::srgba(0.0, 0.0, 0.0, opacity.clamp(0.0, 1.0));
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

#[derive(Component)]
pub(crate) struct ScreenLabel;

#[derive(Component)]
pub(crate) struct HealthText;

#[derive(Component)]
pub(crate) struct HealthFill;

#[derive(Component)]
pub(crate) struct HealthGhost;

/// The row of pips counting the chapter's rooms, at the top right.
#[derive(Component)]
pub(crate) struct ChapterPips;

#[derive(Component)]
pub(crate) struct HealthBarFrame;

/// The rooms of the run cleared so far, at the top right.
#[derive(Component)]
pub(crate) struct RoomCounter;

#[derive(Component)]
pub(crate) struct RoomTransitionOverlay;
