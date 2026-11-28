//! A colour washed over the whole screen, above everything: the white the
//! bonus item gives way in, the black a death ends on and lifts off the
//! screen the run ends on.

use super::*;

/// Above the menus and the touches.
const WASH_Z: i32 = 3;

/// The wash's colour, going from one opacity to another over `over_s`. One
/// that ends clear is taken away; one that ends opaque stays until replaced.
#[derive(Component)]
pub(super) struct Wash {
    color: Color,
    from: f32,
    to: f32,
    over_s: f32,
    elapsed_s: f32,
}

impl Wash {
    pub(super) fn spawn(
        commands: &mut Commands,
        color: Color,
        (from, to): (f32, f32),
        over_s: f32,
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
            BackgroundColor(color.with_alpha(from)),
            GlobalZIndex(WASH_Z),
            Pickable::IGNORE,
            Wash {
                color,
                from,
                to,
                over_s: over_s.max(f32::EPSILON),
                elapsed_s: 0.0,
            },
        ));
    }
}

/// Takes every wash on to its next opacity. It runs on the real clock, so a
/// wash goes on over a freeze and on any screen.
pub(super) fn wash_the_screen(
    mut commands: Commands,
    real: Res<Time<Real>>,
    mut washes: Query<(Entity, &mut Wash, &mut BackgroundColor)>,
) {
    for (entity, mut wash, mut background) in &mut washes {
        wash.elapsed_s += real.delta_secs();
        let t = (wash.elapsed_s / wash.over_s).min(1.0);
        if t >= 1.0 && wash.to <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        background.0 = wash.color.with_alpha(wash.from + (wash.to - wash.from) * t);
    }
}
