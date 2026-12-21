use super::*;
use crate::data::VEIN_STAGES;
use bevy::sprite::Anchor;

/// The veins of dust laid over the hero's sprite, a child of it.
#[derive(Component)]
pub(in crate::game) struct Veins;

/// The sheet of the veins over the clip `clip`, `stage` quarters filled.
pub(in crate::game) fn vein_key(clip: &str, stage: u8) -> String {
    format!("{clip}_veins_{stage}")
}

type VeinedHero<'a> = (
    Entity,
    &'a PlayerBody,
    &'a AnimatedSprite,
    &'a Sprite,
    &'a Anchor,
);

/// The dust the hero holds shows on the body as veins of light, spreading
/// from the heart a stage for each quarter of all they can hold: what tells
/// how long the Sword is and how much the Axe would pour. Laid over the frame
/// the body stands on, turned and faded with it; none show on a clip the
/// body is not whole in, nor on the dying.
pub(in crate::game) fn show_the_veins(
    mut commands: Commands,
    (data, session, sheets): (Res<GameData>, Res<RunSession>, Res<SpriteSheets>),
    heroes: Query<VeinedHero, Without<Veins>>,
    mut veins: Query<(Entity, &ChildOf, &mut Sprite), With<Veins>>,
) {
    let filled = (session.dust / session.dust_capacity(&data).max(1.0)).clamp(0.0, 1.0);
    let stage = u8::try_from((filled * f32::from(VEIN_STAGES)).ceil() as i64).unwrap_or(0);
    for (hero, player, animation, body, anchor) in &heroes {
        let worn = veins.iter_mut().find(|(_, of, _)| of.parent() == hero);
        let sheet = (stage > 0 && player.dying_s.is_none())
            .then(|| sheets.0.get(&vein_key(&animation.sheet, stage)))
            .flatten();
        let Some(sheet) = sheet else {
            if let Some((worn, ..)) = worn {
                commands.entity(worn).despawn();
            }
            continue;
        };
        let laid = Sprite {
            image: sheet.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: sheet.layout.clone(),
                index: body.texture_atlas.as_ref().map_or(0, |atlas| atlas.index),
            }),
            color: Color::from(data.gameplay.dust.bright).with_alpha(body.color.alpha()),
            flip_x: body.flip_x,
            custom_size: body.custom_size,
            ..default()
        };
        match worn {
            Some((_, _, mut sprite)) => *sprite = laid,
            None => {
                commands.entity(hero).with_child((
                    laid,
                    *anchor,
                    Transform::from_xyz(0.0, 0.0, 0.02),
                    Veins,
                ));
            }
        }
    }
}
