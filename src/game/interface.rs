use super::*;
use crate::game::ui_style::load_pixel_art;
use bevy::{
    camera::{RenderTarget, Viewport},
    text::FontSize,
    window::PrimaryWindow,
};

/// Blur behind the bonus screen and the menus, so their cards stand out.
const MODAL_BLUR_RADIUS_PX: f32 = 18.0;

/// The health bar's frame, nine-sliced around the fill: its outer
/// `HEALTH_FRAME_BORDER_PX` image pixels are the frame, drawn
/// `HEALTH_FRAME_SCALE` times larger.
const HEALTH_FRAME_IMAGE: &str = "ui/health_frame.png";
const HEALTH_FRAME_BORDER_PX: f32 = 3.0;
const HEALTH_FRAME_SCALE: f32 = 2.0;
/// How dark the room goes behind the merchant's shelves.
const SHOP_VEIL_ALPHA: f32 = 0.8;

pub(super) fn spawn_interface(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.02, 0.04, 0.0)),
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

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.025, 0.05, 0.0)),
        Visibility::Hidden,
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
                .with_child((
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.77, 0.18, 0.26)),
                    HealthFill,
                ));
            // The health readout, centered over the whole bar. Text draws at
            // the top of its own node, so a full-size parent centers it.
            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    TextShadow {
                        offset: Vec2::ONE,
                        color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                    },
                    HealthText,
                ));
        });

    // The experience bar matches the health bar, in blue, shown
    // standing in the Hub alone.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                top: px(48),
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
            Visibility::Hidden,
            ExperienceBarFrame,
            Pickable::IGNORE,
        ))
        .with_children(|parent| {
            let inset = px(HEALTH_FRAME_BORDER_PX * HEALTH_FRAME_SCALE);
            parent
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
                    BackgroundColor(Color::srgb(0.235, 0.525, 0.961)),
                    ExperienceBarFill,
                ));
            // The reading is centered over the bar like the health readout.
            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    TextShadow {
                        offset: Vec2::ONE,
                        color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                    },
                    ExperienceBarText,
                ));
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(28),
                    ..default()
                },
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow {
                    offset: Vec2::ONE,
                    color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                },
                ExperienceBarLevel,
            ));
        });

    // How far into the run the player is: the rooms cleared, out of all of
    // them.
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
}

#[derive(Component)]
pub(super) struct MenuBackdrop;

pub(super) fn update_menu_modal(
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    mut backdrop: Query<(&mut BackgroundColor, &mut Visibility), With<MenuBackdrop>>,
    mut camera_blur: Query<&mut pause_blur::PauseBlur, With<lighting::UnlitCamera>>,
) {
    let is_modal = matches!(
        screen.get(),
        GameScreen::MainMenu
            | GameScreen::Paused
            | GameScreen::ConfirmLeave
            | GameScreen::Settings
            | GameScreen::Controls
            | GameScreen::Saves
            | GameScreen::Dead
            | GameScreen::Complete
    );
    // The build window dims the room without blurring it: it is the run
    // being looked over, and stays in sight behind the list.
    // The main menu's scene is left bright: its buttons stand on cards.
    let is_veiled = matches!(
        screen.get(),
        GameScreen::Bonus | GameScreen::Build | GameScreen::Shop
    ) || (is_modal && *screen.get() != GameScreen::MainMenu);
    // The blur muffles the room behind a menu. The screens standing over the
    // skyline have no room behind them, but that city, which is pixel art and
    // stays crisp.
    let is_blurred = is_veiled
        && !matches!(screen.get(), GameScreen::Build | GameScreen::Shop)
        && !settings_return.over_the_skyline(*screen.get());

    // The merchant's shelves darken the Hub further, so the wares stand
    // out against it while it goes on moving behind them.
    let veil_alpha = if *screen.get() == GameScreen::Shop {
        SHOP_VEIL_ALPHA
    } else {
        0.36
    };
    for (mut color, mut visibility) in &mut backdrop {
        if is_veiled {
            color.0 = Color::srgba(0.015, 0.02, 0.04, veil_alpha);
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
    for mut blur in &mut camera_blur {
        (blur.radius_pixels, blur.edges_only) = if is_blurred {
            (MODAL_BLUR_RADIUS_PX, 0.0)
        } else {
            (0.0, 1.0)
        };
    }
}

/// Fits the 16:9 view in the window with bars round it, and sizes the room's
/// picture to it, no taller than `window.max_render_height_px`.
pub(super) fn update_letterbox(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera, With<ScreenCamera>>,
    mut targets: Query<&mut RenderTarget, With<RoomCamera>>,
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
    for mut target in &mut targets {
        *target = RenderTarget::from(picture.0.clone());
    }
    for mut sprite in &mut shown {
        sprite.image = picture.0.clone();
    }
}

/// What of the HUD is shown only while a run is being played.
type HudPieces = Or<(With<HealthBarFrame>, With<RoomCounter>)>;

/// The experience bar under the health bar, which only the Hub shows: a run
/// earns nothing until it ends, so there is nothing to watch while one is
/// played.
#[derive(Component)]
pub(crate) struct ExperienceBarFrame;
#[derive(Component)]
pub(super) struct ExperienceBarFill;
#[derive(Component)]
pub(super) struct ExperienceBarText;
#[derive(Component)]
pub(super) struct ExperienceBarLevel;

type ExperienceBarLabels = Or<(With<ExperienceBarText>, With<ExperienceBarLevel>)>;

/// Fills the Hub's experience bar to where the saved game stands and writes
/// its level below it. It is shown only while the Hub itself is on screen:
/// nothing is earned until a run ends, so a run has nothing to watch.
pub(super) fn update_experience_bar(
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    data: Res<GameData>,
    save: Res<PlayerSave>,
    mut frames: Query<&mut Visibility, With<ExperienceBarFrame>>,
    mut fills: Query<&mut Node, With<ExperienceBarFill>>,
    mut readings: Query<(&mut Text, Has<ExperienceBarLevel>), ExperienceBarLabels>,
) {
    let standing = data.gameplay.progression.standing(save.slot().experience);
    for mut node in &mut fills {
        node.width = percent(standing.fraction() * 100.0);
    }
    for (mut text, is_level) in &mut readings {
        let reading = if is_level {
            format!("LVL {}", standing.level)
        } else {
            standing.reading()
        };
        if text.0 != reading {
            text.0 = reading;
        }
    }
    let in_the_hub = session.room_id == RoomConfig::HUB_ID && screen.get().shows_the_hud();
    for mut visibility in &mut frames {
        visibility.set_if_neq(if in_the_hub {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

pub(super) fn update_hud(
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    controls: Res<ControlBindings>,
    mut text_query: Query<&mut Text, With<HealthText>>,
    mut fill_query: Query<&mut Node, With<HealthFill>>,
    mut bar_visibility: Query<&mut Visibility, HudPieces>,
    mut counters: Query<&mut Text, (With<RoomCounter>, Without<HealthText>)>,
) {
    for mut text in &mut text_query {
        text.0 = format!("{:.0}/{:.0}", session.health, session.max_health);
    }
    for mut text in &mut counters {
        text.0 = if session.in_the_test_room() {
            format!(
                "test room: {} for bonuses",
                controls.primary_label(GameAction::ShowBuild)
            )
        } else {
            format!(
                "{} / {} rooms",
                session.rooms_cleared(),
                session.rooms_in_the_run()
            )
        };
    }
    let health_fraction = if session.max_health > 0.0 {
        session.health / session.max_health
    } else {
        0.0
    };
    for mut node in &mut fill_query {
        node.width = percent((health_fraction.clamp(0.0, 1.0) * 100.0).round());
    }
    for mut visibility in &mut bar_visibility {
        *visibility = if screen.get().shows_the_hud() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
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
pub(crate) struct HealthBarFrame;

/// The rooms of the run cleared so far, at the top right.
#[derive(Component)]
pub(crate) struct RoomCounter;

#[derive(Component)]
pub(crate) struct RoomTransitionOverlay;
