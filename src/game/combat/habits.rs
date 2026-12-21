//! The hero's habits, read against them (a type's `habit_guard`, Chapter 9's
//! Framewarden): the kind of blow they have thrown most since the room
//! opened glances off such a body, and a sign over its head shows which.

use super::{blows::BlowSource, *};

/// A kind of blow the hero throws with their own hands, as a body reading
/// their habits tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BlowKind {
    /// A hit of the Attack combo, on the ground or in the air.
    Combo,
    /// A blow of the Heavy.
    Heavy,
    Slam,
    Pounce,
    DashStrike,
}

impl BlowKind {
    /// What a blow from `source` counts as: Grab's hook, the dust let go and
    /// the dust at work are not blows the hero's hands are known by.
    pub(super) fn of(source: BlowSource) -> Option<Self> {
        match source {
            BlowSource::Attack { .. } => Some(Self::Combo),
            BlowSource::Heavy { .. } => Some(Self::Heavy),
            BlowSource::Slam => Some(Self::Slam),
            BlowSource::Pounce => Some(Self::Pounce),
            BlowSource::DashStrike => Some(Self::DashStrike),
            _ => None,
        }
    }

    /// Its frame of a habit sign's sheet.
    fn frame(self) -> usize {
        self as usize
    }
}

/// The blows the hero has thrown since the room opened, by kind, and the
/// kind thrown most: of two thrown as often, the one thrown last.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BlowHabits {
    thrown: [u16; 5],
    pub(crate) most: Option<BlowKind>,
}

impl BlowHabits {
    pub(super) fn note(&mut self, kind: BlowKind) {
        let Some(count) = self.thrown.get_mut(kind as usize) else {
            return;
        };
        *count = count.saturating_add(1);
        let count = *count;
        let most = self
            .most
            .and_then(|most| self.thrown.get(most as usize).copied());
        if most.is_none_or(|most| count >= most) {
            self.most = Some(kind);
        }
    }
}

/// A body read a blow and turned it aside: its sign flares.
#[derive(Message, Clone, Copy)]
pub(in crate::game) struct HabitRead(pub(super) Entity);

/// The sign over a body that reads the hero's habits.
#[derive(Component)]
pub(crate) struct HabitSign {
    pub(crate) enemy: Entity,
    flare_s: f32,
}

/// How long a sign flares as its body turns a blow aside, and how much
/// larger it stands at first.
const FLARE_S: f32 = 0.3;
const FLARE_GROWTH: f32 = 0.6;

/// Shows over every body that reads the hero's habits the kind of blow it
/// turns aside, once there is one, and flares it as it does.
pub(in crate::game) fn show_the_habits(
    mut commands: Commands,
    (time, data, sheets, session): (Res<Time>, Res<GameData>, Res<SpriteSheets>, Res<RunSession>),
    mut read: MessageReader<HabitRead>,
    enemies: Query<(Entity, &EnemyBody, &Transform), Without<DeadEnemy>>,
    mut signs: Query<(Entity, &mut HabitSign, &mut Transform, &mut Sprite), Without<EnemyBody>>,
) {
    let dt = time.delta_secs();
    let flared = read.read().map(|read| read.0).collect::<Vec<_>>();
    for (entity, enemy, transform) in &enemies {
        let Some(guard) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.habit_guard.as_ref())
            .filter(|_| enemy.health > 0.0)
        else {
            continue;
        };
        let Some(most) = session.habits.most else {
            continue;
        };
        let Some(sheet) = sheets.0.get(&guard.sign.sheet) else {
            continue;
        };
        let size = sheet.frame_size * guard.sign.size_h * H_WORLD_UNITS / sheet.frame_size.y;
        let over_head = transform.translation.truncate()
            + Vec2::Y
                * (enemy.visible_top_offset + (0.3 + guard.sign.size_h / 2.0) * H_WORLD_UNITS);
        let index = most.frame().min(sheet.frames.saturating_sub(1));
        let mut found = false;
        for (_, mut sign, mut at, mut sprite) in signs
            .iter_mut()
            .filter(|(_, sign, ..)| sign.enemy == entity)
        {
            found = true;
            if flared.contains(&entity) {
                sign.flare_s = FLARE_S;
            }
            sign.flare_s = (sign.flare_s - dt).max(0.0);
            let flare = sign.flare_s / FLARE_S;
            at.translation = over_head.extend(6.0);
            at.scale = Vec3::splat(1.0 + FLARE_GROWTH * flare);
            sprite.color = Color::WHITE.with_alpha(enemy.veiled.unwrap_or(1.0));
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = index;
            }
        }
        if !found {
            commands.spawn((
                Sprite {
                    custom_size: Some(size),
                    ..Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index,
                        },
                    )
                },
                Transform::from_translation(over_head.extend(6.0)),
                HabitSign {
                    enemy: entity,
                    flare_s: 0.0,
                },
                Unlit,
                RoomEntity,
            ));
        }
    }
    // A sign whose body is down or gone goes with it.
    for (sign_entity, sign, ..) in &signs {
        if !matches!(enemies.get(sign.enemy), Ok((_, enemy, _)) if enemy.health > 0.0) {
            commands.entity(sign_entity).despawn();
        }
    }
}
