//! The run's clock in the bottom right corner, shown while the Run timer
//! setting is on. It reads the time the run's numbers keep (`stats`), which
//! starts once the Hub is left and stands still over the pauses, the bonus
//! screen and the build window. It reads minutes, seconds and hundredths,
//! the hundredths smaller and fainter, and hours once there are any.

use super::*;
use crate::game::ui_style::{TEXT_BODY, TEXT_MUTED, text_shadow};

const SECONDS_PX: f32 = 26.0;
const HUNDREDTHS_PX: f32 = 18.0;

/// The clock's minutes and seconds; its child span holds the hundredths.
#[derive(Component)]
pub(super) struct RunTimer;

#[derive(Component)]
pub(super) struct RunTimerHundredths;

pub(super) fn spawn_run_timer(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            bottom: px(18),
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(SECONDS_PX),
            ..default()
        },
        TextColor(TEXT_BODY),
        text_shadow(),
        Visibility::Hidden,
        RunTimer,
        Pickable::IGNORE,
        children![(
            TextSpan::new(""),
            TextFont {
                font_size: FontSize::Px(HUNDREDTHS_PX),
                ..default()
            },
            TextColor(TEXT_MUTED),
            RunTimerHundredths,
        )],
    ));
}

pub(super) fn update_run_timer(
    screen: Res<State<GameScreen>>,
    settings: Res<PlayerSettings>,
    session: Res<RunSession>,
    stats: Res<PlayerStats>,
    mut clocks: Query<(&mut Text, &mut Visibility), With<RunTimer>>,
    mut hundredths: Query<&mut TextSpan, With<RunTimerHundredths>>,
) {
    let shown = settings
        .run_timer
        .then(|| stats.run_time_s())
        .flatten()
        .filter(|_| screen.get().shows_the_hud() && session.room_id != RoomConfig::HUB_ID);
    let Ok((mut text, mut visibility)) = clocks.single_mut() else {
        return;
    };
    visibility.set_if_neq(if shown.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let Some(time_s) = shown else {
        return;
    };
    let (whole, cents) = clock(time_s);
    if text.0 != whole {
        text.0 = whole;
    }
    for mut span in &mut hundredths {
        if span.0 != cents {
            span.0.clone_from(&cents);
        }
    }
}

/// `time_s` as the clock reads it: `4:07` or `1:04:07`, then `.32`.
fn clock(time_s: f32) -> (String, String) {
    let cents_total = u64::try_from((f64::from(time_s) * 100.0) as i64).unwrap_or(0);
    let (seconds_total, cents) = (cents_total / 100, cents_total % 100);
    let (hours, minutes, seconds) = (
        seconds_total / 3_600,
        seconds_total / 60 % 60,
        seconds_total % 60,
    );
    let whole = if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    };
    (whole, format!(".{cents:02}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_reads_minutes_seconds_and_hundredths_and_hours_once_there_are_any() {
        assert_eq!(clock(0.0), ("0:00".into(), ".00".into()));
        assert_eq!(clock(247.325), ("4:07".into(), ".32".into()));
        assert_eq!(clock(3_847.5), ("1:04:07".into(), ".50".into()));
    }
}
