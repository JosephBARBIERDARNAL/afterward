use super::*;
use crate::data::TellsConfig;
use bevy::text::FontSize;

/// What a number over a body says.
///
/// A number's colour says what dealt the damage and nothing else: the
/// hero's own steel white, a blow a bonus made heavier gold, fire and shock
/// their path's own colour (`paths` of `config/bonuses.yaml`). A critical
/// keeps the colour of whatever dealt it and is told apart by its size
/// alone: written at `critical_px` and slammed down from `critical_slam`
/// times that.
#[derive(Clone, Copy, Debug)]
pub(in crate::game) enum Number {
    /// The damage a blow dealt, `boost` times what it would have dealt
    /// without the run's bonuses: a boosted one is drawn larger, in bold
    /// italic and gold, so a bonus at work is seen on every hit it adds to.
    Dealt {
        damage: f32,
        boost: f32,
        /// The colour of the power that dealt it (a burn's tick, an arc, a
        /// blast), which it is written in, smaller; `None` for the hero's
        /// own blows.
        power: Option<Color>,
        critical: bool,
    },
    /// The damage the player (or their double) took, and how much more a
    /// bonus soaked, written beside it.
    Taken { damage: f32, soaked: f32 },
    /// Health given back.
    Healed(f32),
}

pub(in crate::game) fn spawn_damage_number(
    commands: &mut Commands,
    tells: &TellsConfig,
    position: Vec3,
    number: Number,
) {
    let critical = matches!(number, Number::Dealt { critical: true, .. });
    let (text, color, font_px, role) = match number {
        Number::Dealt {
            damage,
            boost,
            power,
            critical,
        } => {
            let boosted = power.is_none() && boost > 1.001;
            let color = match (power, boosted) {
                (Some(color), _) => color,
                (None, true) => Color::from(tells.boosted_color),
                (None, false) => Color::WHITE,
            };
            let font_px = match () {
                // A critical is told by its size, whatever dealt it.
                _ if critical => tells.critical_px,
                _ if power.is_some() => tells.power_px,
                _ if boosted => {
                    tells.dealt_px
                        * (1.0 + (boost - 1.0) * tells.boosted_number_growth)
                            .min(tells.boosted_number_max)
                }
                _ => tells.dealt_px,
            };
            let role = match () {
                _ if critical => Some(FontRole::Display),
                _ if boosted => Some(FontRole::BoldItalic),
                _ => None,
            };
            (format!("{damage:.0}"), color, font_px, role)
        }
        Number::Taken { damage, .. } => (
            format!("{damage:.0}"),
            Color::srgb(1.0, 0.15, 0.18),
            tells.taken_px,
            None,
        ),
        Number::Healed(healed) => (
            format!("+{healed:.0}"),
            Color::from(tells.healed_color),
            tells.healed_px,
            Some(FontRole::BoldItalic),
        ),
    };
    let mut spawned = commands.spawn((
        Text2d::new(text),
        TextFont {
            font_size: FontSize::Px(font_px * fonts::FLOATING_TEXT_RESOLUTION),
            ..default()
        },
        TextColor(color),
        Transform::from_translation(position + Vec3::new(0.0, 34.0, 20.0))
            .with_scale(Vec3::splat(fonts::FLOATING_TEXT_RESOLUTION.recip())),
        DamageNumber {
            timer: Timer::from_seconds(if critical { 0.8 } else { 0.65 }, TimerMode::Once),
            color,
            slam: if critical { tells.critical_slam } else { 1.0 },
        },
        Unlit,
        RoomEntity,
    ));
    if let Some(role) = role {
        spawned.insert(role);
    }
    // What a bonus soaked rides beside the damage that got through.
    if let Number::Taken { soaked, .. } = number
        && soaked >= 0.5
    {
        let color = Color::from(tells.soaked_color);
        commands.spawn((
            Text2d::new(format!("-{soaked:.0} soaked")),
            TextFont {
                font_size: FontSize::Px(tells.soaked_px * fonts::FLOATING_TEXT_RESOLUTION),
                ..default()
            },
            TextColor(color),
            FontRole::BoldItalic,
            Transform::from_translation(position + Vec3::new(0.0, 18.0, 20.0))
                .with_scale(Vec3::splat(fonts::FLOATING_TEXT_RESOLUTION.recip())),
            DamageNumber {
                timer: Timer::from_seconds(0.8, TimerMode::Once),
                color,
                slam: 1.0,
            },
            Unlit,
            RoomEntity,
        ));
    }
}

pub(in crate::game) fn set_enemy_animation(
    sprite: &mut Sprite,
    animation: &mut AnimatedSprite,
    sheets: &SpriteSheets,
    type_id: &EnemyTypeId,
    action: &str,
) -> bool {
    // A type whose sheets are named after it and the action (`<type>_<action>`)
    // needs no line below.
    let own = format!("{type_id}_{action}");
    let own_walk = format!("{type_id}_walk");
    let key = match action {
        _ if sheets.0.contains_key(&own) => own.as_str(),
        // A type with sheets of its own and none for the air leaps in its walk.
        "jump" | "fall" if sheets.0.contains_key(&own_walk) => own_walk.as_str(),
        // Without dedicated art, an enemy holds its idle.
        _ => type_id.idle_sheet(),
    };
    let Some(sheet) = sheets.0.get(key) else {
        return false;
    };
    if animation.sheet == key {
        return false;
    }
    sprite.image = sheet.image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: sheet.layout.clone(),
        index: 0,
    });
    animation.sheet = key.to_string();
    animation.frame = 0;
    animation.frames = sheet.frames;
    animation.looping =
        matches!(action, "walk" | "idle" | "jump" | "fall") && !key.ends_with("_jump");
    animation.timer = Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn received_damage_is_red_and_a_soaked_share_is_written_beside_it() {
        let data =
            GameData::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
                .expect("the game data should be valid");
        let mut app = App::new();
        app.insert_resource(data);
        app.add_systems(Startup, |mut commands: Commands, data: Res<GameData>| {
            spawn_damage_number(
                &mut commands,
                &data.gameplay.effects.tells,
                Vec3::ZERO,
                Number::Taken {
                    damage: 8.0,
                    soaked: 2.0,
                },
            );
        });
        app.update();

        let mut numbers = app.world_mut().query::<(&Text2d, &TextColor)>();
        let colors = numbers
            .iter(app.world())
            .map(|(text, color)| (text.0.clone(), color.0))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(colors.get("8"), Some(&Color::srgb(1.0, 0.15, 0.18)));
        assert!(colors.contains_key("-2 soaked"));
    }
}
