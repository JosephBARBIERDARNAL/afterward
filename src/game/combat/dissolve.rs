//! A body eaten away from the wound (`EnemyDeath::Dissolve`): it lies where
//! it fell for a beat, then the art pixels nearest where the killing blow
//! went in go first and the eating spreads out over the rest of it, the edge
//! burning as it goes. For that last moment the body is redrawn on a quad of
//! its own carrying `DissolveMaterial`, which keeps playing its death clip
//! while it is taken. Tuned from `moments.enemy_exit.dissolve` of
//! `config/gameplay.yaml`.

use super::*;
use crate::game::shaders::{DissolveMaterial, DissolveSettings, ShadedQuad};
use bevy::sprite::Anchor;

/// A dead body being eaten away.
#[derive(Component)]
pub(in crate::game) struct Dissolving {
    /// Where the blow went in, across the frame and down it from 0 to 1.
    wound: Vec2,
    /// The material of the quad the body is redrawn on, hung the moment the
    /// eating starts.
    hung: Option<Handle<DissolveMaterial>>,
}

impl Dissolving {
    /// The wound a blow leaves: a body is shoved away along the blow, so
    /// what struck it was on the other side of it. `offset` is how far out
    /// from the middle of the frame that side lies.
    pub(in crate::game) fn from_the_blow(along: Vec2, offset: f32) -> Self {
        Self {
            // A frame is measured down from its top and the world up from
            // the floor, so a body knocked upward was struck from below.
            wound: Vec2::splat(0.5) - Vec2::new(along.x, -along.y) * offset,
            hung: None,
        }
    }
}

/// What the eating needs to redraw a body.
#[derive(SystemParam)]
pub(in crate::game) struct DissolveAssets<'w> {
    sheets: Res<'w, SpriteSheets>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    materials: ResMut<'w, Assets<DissolveMaterial>>,
    quad: Res<'w, ShadedQuad>,
}

/// Eats every body that has lain its beat: hangs its quad as the eating
/// starts, keeps it on the frame the body is drawn on, and takes the body
/// away once nothing of it is left.
pub(in crate::game) fn eat_the_dead(
    (mut commands, data): (Commands, Res<GameData>),
    mut assets: DissolveAssets,
    mut dead: Query<(
        Entity,
        &mut Dissolving,
        &DeadEnemy,
        &AnimatedSprite,
        &mut Sprite,
        &Anchor,
    )>,
) {
    let eating = &data.gameplay.moments.enemy_exit.dissolve;
    let lies_for = 1.0 - eating.eats_over.clamp(f32::EPSILON, 1.0);
    for (entity, mut dissolving, dead_enemy, animation, mut sprite, anchor) in &mut dead {
        let eaten = (dead_enemy.timer.fraction() - lies_for) / (1.0 - lies_for);
        if eaten <= 0.0 {
            continue;
        }
        // Nothing of it is left: it goes now rather than lying on as an
        // empty frame.
        if eaten >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(sheet) = assets.sheets.0.get(&animation.sheet) else {
            continue;
        };
        // The frame of the sheet the body is drawn on this very frame, so
        // its death clip plays on while it is taken.
        let Some(frame) = sprite
            .texture_atlas
            .as_ref()
            .zip(assets.layouts.get(&sheet.layout))
            .and_then(|(atlas, layout)| {
                let cell = layout.textures.get(atlas.index)?;
                let across = layout.size.as_vec2();
                Some(Vec4::new(
                    cell.min.x as f32 / across.x,
                    cell.min.y as f32 / across.y,
                    cell.width() as f32 / across.x,
                    cell.height() as f32 / across.y,
                ))
            })
        else {
            continue;
        };
        // Each body's roughness is seeded from itself, so two never come
        // apart alike.
        let state = Vec4::new(
            eaten,
            eating.edge_width,
            if sprite.flip_x { -1.0 } else { 1.0 },
            (entity.index_u32() % 97) as f32 / 97.0,
        );
        // The body itself is not drawn while the quad stands in for it.
        sprite.color = sprite.color.with_alpha(0.0);
        if let Some(hung) = dissolving.hung.as_ref() {
            if let Some(mut material) = assets.materials.get_mut(hung) {
                material.settings.frame = frame;
                material.settings.state = state;
            }
            continue;
        }
        let edge = LinearRgba::from(Color::from(eating.edge_color));
        let material = assets.materials.add(DissolveMaterial {
            settings: DissolveSettings {
                edge: Vec4::new(edge.red, edge.green, edge.blue, eating.edge_strength),
                frame,
                state,
                grid: Vec4::new(
                    sheet.frame_size.x,
                    sheet.frame_size.y,
                    dissolving.wound.x,
                    dissolving.wound.y,
                ),
            },
            sheet: sheet.image.clone(),
        });
        // A body is drawn about its origin, half an `Anchor` off the middle
        // of its frame, and the quad has to stand exactly where it stood.
        let quad = (
            Mesh2d(assets.quad.0.clone()),
            MeshMaterial2d(material.clone()),
            Transform::from_translation((-anchor.0 * sheet.frame_size).extend(0.0))
                .with_scale(sheet.frame_size.extend(1.0)),
        );
        commands.entity(entity).with_child(quad);
        dissolving.hung = Some(material);
    }
}
