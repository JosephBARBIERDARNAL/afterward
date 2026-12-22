//! The panels round the stage: the roster (the hero's weapons and the sounds,
//! then a row a chapter, its number for its scenery and a face an enemy), what
//! the subject on show can do, and the bar the take is played from. They
//! say as little as they can: whatever is pointed at says the rest.

use super::*;
use crate::game::ui_style::{ACCENT, PANEL, TEXT, TEXT_DIM, TEXT_MUTED, label, load_pixel_art};
use bevy::{
    ui::{RelativeCursorPosition, UiTargetCamera},
    window::PrimaryWindow,
};
use icons::{Icon, Icons};
use orders::Press;

const EDGE_PX: f32 = 14.0;
const FACE_PX: f32 = 50.0;
const NUMBER_PX: f32 = 22.0;
const BAR_PX: f32 = 104.0;
const SIDE_PX: f32 = 216.0;
/// The same for the hero's clips and the sounds, which are many.
const WIDE_SIDE_PX: f32 = 470.0;
const NAME_PX: f32 = 22.0;
const ACT_PX: f32 = 17.0;
const SMALL_PX: f32 = 14.0;
const FACE: Color = Color::srgba(1.0, 1.0, 1.0, 0.05);
const POINTED: Color = Color::srgba(1.0, 1.0, 1.0, 0.16);
const CHOSEN: Color = Color::srgba(0.851, 0.22, 0.322, 0.3);

/// Everything the gallery draws over the stage.
#[derive(Component)]
pub(super) struct PanelsRoot;

/// What a button's ground is when it is not pointed at.
#[derive(Component)]
pub(super) struct Ground(Color);

/// The words of whatever is pointed at.
#[derive(Component)]
pub(in crate::game) struct Hint;

fn panel(node: Node) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::all(px(10)),
            border_radius: BorderRadius::all(px(10)),
            ..node
        },
        BackgroundColor(PANEL),
        Pickable::IGNORE,
    )
}

/// A button's bundle, `node` its shape.
fn press(
    order: Order,
    hint: impl Into<String>,
    chosen: bool,
    ground: Color,
    node: Node,
) -> impl Bundle {
    let ground = if chosen { CHOSEN } else { ground };
    (
        Node {
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            ..node
        },
        BackgroundColor(ground),
        Ground(ground),
        RelativeCursorPosition::default(),
        Press {
            order,
            hint: hint.into(),
        },
    )
}

pub(super) struct Drawn<'a> {
    pub(super) gallery: &'a Gallery,
    pub(super) data: &'a GameData,
    pub(super) sheets: &'a SpriteSheets,
    pub(super) layouts: &'a Assets<TextureAtlasLayout>,
    pub(super) icons: &'a Icons,
    pub(super) asset_server: &'a AssetServer,
}

pub(super) fn lay_out(
    mut commands: Commands,
    mut gallery: ResMut<Gallery>,
    (data, sheets, layouts, asset_server): (
        Res<GameData>,
        Res<SpriteSheets>,
        Res<Assets<TextureAtlasLayout>>,
        Res<AssetServer>,
    ),
    icons: Local<Icons>,
    screen: Query<Entity, With<ScreenCamera>>,
    roots: Query<Entity, With<PanelsRoot>>,
) {
    if !gallery.stale || gallery.shots.as_ref().is_some_and(|shots| !shots.panels) {
        return;
    }
    gallery.stale = false;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Ok(screen) = screen.single() else {
        return;
    };
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            UiTargetCamera(screen),
            GlobalZIndex(10),
            Pickable::IGNORE,
            PanelsRoot,
        ))
        .id();
    if gallery.bare {
        return;
    }
    let drawn = Drawn {
        gallery: &gallery,
        data: &data,
        sheets: &sheets,
        layouts: &layouts,
        icons: &icons,
        asset_server: &asset_server,
    };
    commands.entity(root).with_children(|root| {
        drawn.roster(root);
        drawn.acts(root);
        drawn.bar(root);
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(px(8), px(4)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.024, 0.04, 0.96)),
            GlobalZIndex(11),
            Visibility::Hidden,
            Pickable::IGNORE,
            Hint,
            children![label("", SMALL_PX, TEXT)],
        ));
    });
}

/// Whether an act is one of many of its kind, named small under the others.
fn small(named: &ActName) -> bool {
    match &named.act {
        Act::Clip(_) | Act::Sound(..) | Act::View(View::Prop(_)) => true,
        Act::View(View::Room(_)) => named.name.starts_with("room_"),
        _ => false,
    }
}

/// `blade_unit` as `blade unit`.
fn words(id: &str) -> String {
    id.replace('_', " ")
}

impl Drawn<'_> {
    /// The enemy's face: the square of its first idle frame its marker shows.
    fn face(&self, enemy: &EnemyTypeId) -> Option<ImageNode> {
        let sheet = self.sheets.0.get(enemy.idle_sheet())?;
        let cell = self.layouts.get(&sheet.layout)?.textures.first()?.as_rect();
        let head = self.data.enemies.types.get(enemy)?.head_px;
        let rect = head.map_or(cell, |head| {
            let from = cell.min + Vec2::new(head.x, head.y);
            Rect::from_corners(from, from + Vec2::splat(head.size))
        });
        Some(ImageNode {
            image: sheet.image.clone(),
            rect: Some(rect),
            ..default()
        })
    }

    fn roster(&self, root: &mut ChildSpawnerCommands) {
        let shown = &self.gallery.subject;
        let stronger = shown
            .enemy()
            .is_some_and(|enemy| orders::is_stronger(self.data, enemy));
        root.spawn((panel(Node {
            left: px(EDGE_PX),
            top: px(EDGE_PX),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            ..default()
        }),))
            .with_children(|roster| {
                roster
                    .spawn((
                        Node {
                            column_gap: px(4),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|row| {
                        self.scenery(row, HUB);
                        for weapon in self.data.weapons.weapons.keys() {
                            let path = format!("ui/marks/weapons/{weapon}.png");
                            let mark = ImageNode::new(load_pixel_art(self.asset_server, path));
                            let hero = Subject::hero(self.data, weapon);
                            self.tile(row, hero, &format!("hero {weapon}"), Some(mark));
                        }
                        let note = self.icons.image(Icon::Sound, TEXT);
                        self.tile(row, Subject::Sounds, SOUNDS, Some(note));
                    });
                for cast in casts(self.data) {
                    roster
                        .spawn((
                            Node {
                                column_gap: px(4),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|row| {
                            self.scenery(row, cast.chapter_id);
                            let faces = cast
                                .slots
                                .into_iter()
                                .map(|slot| {
                                    slot.map(
                                        |slot| {
                                            if stronger { slot.stronger } else { slot.base }
                                        },
                                    )
                                })
                                .chain([cast.boss]);
                            for enemy in faces {
                                self.enemy(row, enemy);
                            }
                        });
                }
                roster
                    .spawn((
                        Node {
                            column_gap: px(4),
                            margin: UiRect::new(px(NUMBER_PX + 4.0), px(0), px(6), px(0)),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|row| {
                        let hint = match shown {
                            Subject::Enemy(_) => {
                                self.icon(
                                    row,
                                    Icon::Stronger,
                                    Order::Stronger,
                                    "stronger  E",
                                    stronger,
                                );
                                "armor  A"
                            }
                            Subject::Hero(_) => "dust held  A",
                            Subject::Scenery(_) | Subject::Sounds => return,
                        };
                        let armor = self.gallery.armor;
                        row.spawn(press(
                            Order::Armor,
                            hint,
                            armor > 0,
                            Color::NONE,
                            Node {
                                height: px(36),
                                min_width: px(36),
                                padding: UiRect::horizontal(px(7)),
                                column_gap: px(6),
                                ..default()
                            },
                        ))
                        .with_children(|button| {
                            if shown.enemy().is_some() {
                                button.spawn(self.icons.draw(Icon::Shield, TEXT));
                            } else {
                                let path = "ui/marks/dust.png";
                                button.spawn((
                                    Node {
                                        width: px(24),
                                        height: px(24),
                                        ..default()
                                    },
                                    ImageNode::new(load_pixel_art(self.asset_server, path)),
                                    Pickable::IGNORE,
                                ));
                            }
                            if armor > 0 {
                                button.spawn(label(armor.to_string(), ACT_PX, TEXT));
                            }
                        });
                    });
            });
    }

    /// The number of a place, which shows its scenery.
    fn scenery(&self, row: &mut ChildSpawnerCommands, place: u8) {
        let subject = Subject::Scenery(place);
        let chosen = self.gallery.subject == subject;
        let hint = format!("{} scenery", words(&subject.to_string()));
        row.spawn(press(
            Order::Pick(subject),
            hint,
            chosen,
            Color::NONE,
            Node {
                width: px(NUMBER_PX),
                height: px(FACE_PX),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child(label(
            place.to_string(),
            SMALL_PX,
            if chosen { TEXT } else { TEXT_MUTED },
        ));
    }

    fn enemy(&self, row: &mut ChildSpawnerCommands, enemy: Option<EnemyTypeId>) {
        // A slot another chapter has shown already.
        let Some(enemy) = enemy else {
            row.spawn((
                Node {
                    width: px(FACE_PX),
                    height: px(FACE_PX),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            return;
        };
        let (hint, face) = (words(&enemy), self.face(&enemy));
        self.tile(row, Subject::Enemy(enemy), &hint, face);
    }

    fn tile(
        &self,
        row: &mut ChildSpawnerCommands,
        subject: Subject,
        hint: &str,
        face: Option<ImageNode>,
    ) {
        let shape = Node {
            width: px(FACE_PX),
            height: px(FACE_PX),
            justify_content: JustifyContent::Center,
            ..default()
        };
        let chosen = subject == self.gallery.subject;
        row.spawn(press(Order::Pick(subject), hint, chosen, FACE, shape))
            .insert(Outline::new(
                px(2),
                px(0),
                if chosen { ACCENT } else { Color::NONE },
            ))
            .with_children(|tile| {
                if let Some(face) = face {
                    tile.spawn((
                        Node {
                            width: px(FACE_PX - 8.0),
                            height: px(FACE_PX - 8.0),
                            ..default()
                        },
                        face,
                        Pickable::IGNORE,
                    ));
                }
            });
    }

    fn icon(
        &self,
        row: &mut ChildSpawnerCommands,
        icon: Icon,
        order: Order,
        hint: &str,
        chosen: bool,
    ) {
        row.spawn(press(
            order,
            hint,
            chosen,
            Color::NONE,
            Node {
                width: px(36),
                height: px(36),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|button| {
            button.spawn(self.icons.draw(icon, TEXT));
        });
    }

    fn acts(&self, root: &mut ChildSpawnerCommands) {
        root.spawn((panel(Node {
            right: px(EDGE_PX),
            top: px(EDGE_PX),
            width: px(match self.gallery.subject {
                Subject::Hero(_) | Subject::Sounds => WIDE_SIDE_PX,
                _ => SIDE_PX,
            }),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        }),))
            .with_children(|side| {
                side.spawn(label(
                    words(&self.gallery.subject.to_string()).replace('.', " "),
                    NAME_PX,
                    TEXT,
                ))
                .insert(Node {
                    margin: UiRect::new(px(8), px(0), px(2), px(8)),
                    ..default()
                });
                let mut group = None;
                for named in &self.gallery.acts {
                    let of = match named.act {
                        Act::Attack(_) | Act::Move(_) => 0,
                        Act::Appear | Act::Hurt | Act::Turn(_) | Act::Die => 1,
                        Act::Fight(_) => 2,
                        _ if small(named) => continue,
                        _ => 0,
                    };
                    if group.replace(of).is_some_and(|before| before != of) {
                        side.spawn(Node {
                            height: px(8),
                            ..default()
                        });
                    }
                    self.act(side, named);
                }
                side.spawn((
                    Node {
                        margin: UiRect::top(px(12)),
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(2),
                        row_gap: px(2),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|clips| {
                    for named in &self.gallery.acts {
                        if !small(named) {
                            continue;
                        }
                        let chosen = named.act == self.gallery.act;
                        clips
                            .spawn(press(
                                Order::Show(named.act.clone()),
                                "",
                                chosen,
                                Color::NONE,
                                Node {
                                    padding: UiRect::axes(px(7), px(3)),
                                    ..default()
                                },
                            ))
                            .with_child(label(
                                named.label(),
                                SMALL_PX,
                                if chosen { TEXT } else { TEXT_MUTED },
                            ));
                    }
                });
            });
    }

    /// One act, and under an attack on show the numbers it is written with.
    fn act(&self, side: &mut ChildSpawnerCommands, named: &ActName) {
        let chosen = named.act == self.gallery.act;
        side.spawn(press(
            Order::Show(named.act.clone()),
            "",
            chosen,
            Color::NONE,
            Node {
                padding: UiRect::axes(px(8), px(4)),
                ..default()
            },
        ))
        .with_child(label(
            named.label(),
            ACT_PX,
            if chosen { TEXT } else { TEXT_DIM },
        ));
        let Act::Attack(index) = named.act else {
            return;
        };
        let attack = self
            .data
            .enemies
            .types
            .get(self.gallery.subject.enemy().map_or("", |enemy| &**enemy))
            .and_then(|profile| acts::attacks(profile).get(index).copied());
        let Some(attack) = attack.filter(|_| chosen) else {
            return;
        };
        let mut numbers = Vec::new();
        if let Some(damage) = attack.damage.or(attack.damage_per_hit) {
            let hits = attack.hits.filter(|hits| *hits > 1);
            numbers.push(match hits {
                Some(hits) => format!("{damage} dmg x{hits}"),
                None => format!("{damage} dmg"),
            });
        }
        if let Some(reach_h) = attack
            .start_range_h
            .or(attack.hitbox_h.map(|hitbox| hitbox.right()))
        {
            numbers.push(format!("{} H", (reach_h * 100.0).round() / 100.0));
        }
        numbers.push(format!("{} s", attack.cooldown_s));
        side.spawn(label(numbers.join("  "), SMALL_PX, TEXT_MUTED))
            .insert(Node {
                margin: UiRect::new(px(8), px(0), px(3), px(6)),
                ..default()
            });
    }

    fn bar(&self, root: &mut ChildSpawnerCommands) {
        let gallery = self.gallery;
        root.spawn((panel(Node {
            left: px(EDGE_PX),
            right: px(EDGE_PX),
            bottom: px(EDGE_PX),
            height: px(BAR_PX),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        }),))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        height: px(36),
                        align_items: AlignItems::Center,
                        column_gap: px(4),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    let (icon, hint) = if gallery.playing {
                        (Icon::Pause, "pause  Space")
                    } else {
                        (Icon::Play, "play  Space")
                    };
                    self.icon(row, icon, Order::Play, hint, false);
                    let (speed, written) = SPEEDS.get(gallery.speed).copied().unwrap_or((1.0, ""));
                    row.spawn(press(
                        Order::Speed,
                        "speed  S",
                        speed < 1.0,
                        Color::NONE,
                        Node {
                            width: px(58),
                            height: px(36),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .with_child(label(written, ACT_PX, TEXT));
                    self.icon(
                        row,
                        Icon::Hitboxes,
                        Order::Hitboxes,
                        "hitboxes  B",
                        gallery.hitboxes,
                    );
                    self.icon(row, Icon::Zoom, Order::Zoom, "zoom  Z", false);
                    row.spawn((label("", ACT_PX, TEXT), timeline::Reading))
                        .insert(Node {
                            margin: UiRect::left(px(10)),
                            flex_grow: 1.0,
                            ..default()
                        });
                    let done = gallery.copied.is_some();
                    row.spawn(press(
                        Order::Copy,
                        "copy for a prompt  C",
                        done,
                        Color::NONE,
                        Node {
                            height: px(36),
                            padding: UiRect::horizontal(px(9)),
                            column_gap: px(10),
                            ..default()
                        },
                    ))
                    .with_children(|button| {
                        button.spawn((label("", ACT_PX, TEXT_DIM), timeline::AddressShown));
                        let icon = if done { Icon::Done } else { Icon::Copy };
                        button.spawn(self.icons.draw(icon, TEXT));
                    });
                });
                bar.spawn((
                    Node {
                        height: px(40),
                        width: percent(100),
                        ..default()
                    },
                    RelativeCursorPosition::default(),
                    timeline::Line,
                ));
            });
    }
}

pub(super) fn light_what_is_pointed_at(
    mut presses: Query<
        (&RelativeCursorPosition, &Ground, &mut BackgroundColor),
        Changed<RelativeCursorPosition>,
    >,
) {
    for (cursor, ground, mut shown) in &mut presses {
        shown.0 = if cursor.cursor_over() && ground.0 != CHOSEN {
            POINTED
        } else {
            ground.0
        };
    }
}

/// Says what is pointed at, beside the pointer and never off the screen.
pub(super) fn show_the_hint(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<&Camera, With<ScreenCamera>>,
    scale: Res<UiScale>,
    presses: Query<(&RelativeCursorPosition, &Press)>,
    mut hints: Query<(&mut Node, &mut Visibility, &Children), With<Hint>>,
    mut texts: Query<&mut Text>,
) {
    let Ok((mut node, mut visibility, children)) = hints.single_mut() else {
        return;
    };
    let pointed = presses
        .iter()
        .find(|(cursor, press)| cursor.cursor_over() && !press.hint.is_empty());
    let view = cameras
        .single()
        .ok()
        .and_then(|camera| camera.logical_viewport_rect());
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    let (Some((_, press)), Some(view), Some(cursor)) = (pointed, view, cursor) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let at = (cursor - view.min) / scale.0;
    let size = view.size() / scale.0;
    // Past the middle of the view, it is written the other way.
    (node.left, node.right) = if at.x < size.x / 2.0 {
        (px(at.x + 18.0), auto())
    } else {
        (auto(), px(size.x - at.x + 8.0))
    };
    node.top = px((at.y - 34.0).max(4.0));
    visibility.set_if_neq(Visibility::Inherited);
    for child in children.iter() {
        if let Ok(mut text) = texts.get_mut(child)
            && text.0 != press.hint
        {
            text.0.clone_from(&press.hint);
        }
    }
}
