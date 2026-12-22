//! The hero on show: each move is asked for with the player's own keys, held
//! and let go frame by frame, so it goes exactly as it would in their hands.

use super::*;
use crate::{
    data::{BonusFamily, WeaponConfig},
    game::{combat::Hurt, player::vein_key},
};
use stage::CUE;
use track::Beat;

/// What the hero can be shown doing, with the weapon they hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) enum Move {
    Combo,
    AirCombo,
    Heavy,
    Slam,
    Dash,
    AirDash,
    Run,
    Jump,
    DoubleJump,
    WallJump,
    Ledge,
    Release,
    Grab,
    Pounce,
}

impl Move {
    pub(super) const ALL: [(Self, &str); 14] = [
        (Self::Combo, "attack"),
        (Self::AirCombo, "air_attack"),
        (Self::Heavy, "heavy"),
        (Self::Slam, "slam"),
        (Self::Release, "release"),
        (Self::Grab, "grab"),
        (Self::Pounce, "pounce"),
        (Self::Dash, "dash"),
        (Self::AirDash, "air_dash"),
        (Self::Run, "run"),
        (Self::Jump, "jump"),
        (Self::DoubleJump, "double_jump"),
        (Self::WallJump, "wall_jump"),
        (Self::Ledge, "ledge"),
    ];

    /// Where the hero's feet start on the gallery's stage, in H, and the way
    /// they face.
    pub(super) fn starts(self, floor_h: f32) -> (Vec2, f32) {
        match self {
            Self::Run => (Vec2::new(5.0, floor_h), 1.0),
            Self::WallJump => (Vec2::new(5.2, floor_h), -1.0),
            // In mid-air, just short of the stage's ledge.
            Self::Ledge => (Vec2::new(12.6, floor_h + 3.6), 1.0),
            _ => (Vec2::new(8.0, floor_h), 1.0),
        }
    }

    /// How far off a body stands for it to land on, if it lands on any.
    pub(super) fn target_h(self) -> Option<f32> {
        match self {
            Self::Combo | Self::AirCombo | Self::Heavy | Self::Slam => Some(1.0),
            Self::Release => Some(1.5),
            Self::Dash => Some(2.0),
            Self::Grab | Self::Pounce => Some(5.0),
            _ => None,
        }
    }

    /// The fewest units of dust it can be thrown with.
    pub(super) fn dust_units(self) -> u8 {
        u8::from(matches!(self, Self::Release | Self::Grab | Self::Pounce))
    }

    /// What is held for the frame `since` frames past its cue, `hands` having
    /// done what they did up to there.
    fn held(
        self,
        since: usize,
        player: &PlayerBody,
        weapon: &WeaponConfig,
        presses: usize,
    ) -> Vec<GameAction> {
        use GameAction::{Attack, Dash, Grab, Jump, MoveDown, MoveLeft, MoveRight, Pounce};
        let tap = |action| if since == 0 { vec![action] } else { Vec::new() };
        // A blow is asked for as the one before ends, a press at a time.
        let next_blow = |blows: usize| {
            presses < blows && player.strike.is_none() && player.attack_held_s.is_none()
        };
        let mut held = Vec::new();
        let mut hold = |action, when: bool| {
            if when {
                held.push(action);
            }
        };
        match self {
            Self::Combo => hold(Attack, next_blow(weapon.attack.steps.len())),
            Self::AirCombo => {
                // Jumped twice: a long combo outlasts one jump.
                hold(Jump, since < 14 || (20..38).contains(&since));
                let up = since > 6 && !player.grounded;
                hold(Attack, up && next_blow(weapon.air_attack.steps.len()));
            }
            Self::Heavy => {
                let charge_s = weapon.heavy.charge_s + 0.1;
                let charging = player.attack_held_s.is_some_and(|held_s| held_s < charge_s);
                hold(Attack, since == 0 || charging);
            }
            Self::Slam => {
                hold(Jump, since < 18);
                hold(MoveDown, (18..26).contains(&since));
                hold(Attack, (20..22).contains(&since));
            }
            Self::Dash => return tap(Dash),
            Self::AirDash => {
                hold(Jump, since < 14);
                hold(Dash, since == 16);
            }
            Self::Run => hold(MoveRight, since < 84),
            Self::Jump => hold(Jump, since < 20),
            Self::DoubleJump => {
                hold(Jump, since < 14 || (24..38).contains(&since));
            }
            Self::WallJump => {
                hold(MoveLeft, since < 40);
                hold(Jump, since < 20 || (42..56).contains(&since));
            }
            Self::Ledge => hold(MoveRight, since < 20),
            Self::Release => return tap(GameAction::Release),
            Self::Grab => return tap(Grab),
            Self::Pounce => return tap(Pounce),
        }
        held
    }

    /// How many frames past its cue it goes on being asked for, at least.
    fn asked_for(self) -> usize {
        match self {
            Self::Run => 84,
            Self::DoubleJump => 38,
            Self::WallJump => 56,
            _ => 26,
        }
    }

    /// Where it is written, down its file key by key.
    pub(super) fn written_at(self) -> (&'static str, Vec<&'static str>) {
        const GAMEPLAY: &str = "config/gameplay.yaml";
        match self {
            Self::Combo => (WEAPONS, vec!["    attack:"]),
            Self::AirCombo => (WEAPONS, vec!["    air_attack:"]),
            Self::Heavy => (WEAPONS, vec!["    heavy:"]),
            Self::Slam => (WEAPONS, vec!["    slam:"]),
            Self::Dash | Self::AirDash => (GAMEPLAY, vec!["player:", "  dash:"]),
            Self::Run => (GAMEPLAY, vec!["player:", "  max_speed_h_s:"]),
            Self::Jump => (GAMEPLAY, vec!["player:", "  jump_impulse_h_s:"]),
            Self::DoubleJump => ("config/bonuses.yaml", vec!["  - id: double_jump"]),
            Self::WallJump => (GAMEPLAY, vec!["player:", "  wall:"]),
            Self::Ledge => (GAMEPLAY, vec!["player:", "  ledge:"]),
            Self::Release => (GAMEPLAY, vec!["dust:", "  release:"]),
            Self::Grab => (GAMEPLAY, vec!["player:", "  techniques:", "    grab:"]),
            Self::Pounce => (GAMEPLAY, vec!["player:", "  techniques:", "    pounce:"]),
        }
    }
}

/// The weapons' file, under the asset root.
pub(super) const WEAPONS: &str = "config/weapons.yaml";

/// More than any move takes.
const DUMMY_HEALTH: f32 = 10_000.0;

/// What a hero's sheet is keyed by, before its clip.
const SHEET: &str = "player_";

/// The hero's own clips, without the veins laid over them.
pub(super) fn clips(sheets: &SpriteSheets) -> impl Iterator<Item = &str> {
    let veins = vein_key("", 0);
    let veins = veins.trim_end_matches('0').to_owned();
    sheets
        .0
        .keys()
        .filter_map(|key| key.strip_prefix(SHEET))
        .filter(move |clip| !clip.contains(&veins))
}

/// The keys the take holds for the hero.
#[derive(Default)]
pub(in crate::game) struct Hands {
    held: Vec<GameAction>,
    before: Vec<GameAction>,
    /// How many blows were asked for.
    presses: usize,
}

/// Readies the hands for the frame about to be played.
pub(super) fn ready_the_hands(
    mut gallery: ResMut<Gallery>,
    data: Res<GameData>,
    session: Res<RunSession>,
    players: Query<&PlayerBody>,
) {
    let Act::Move(shown) = gallery.act else {
        gallery.hands = Hands::default();
        return;
    };
    let at = gallery.track.at;
    if at == 0 {
        gallery.hands = Hands::default();
    }
    // Let go of in mid-air, the hero steers from the first frame.
    let cue = if shown == Move::Ledge { 0 } else { CUE };
    let weapon = data.weapon(session.weapon.as_ref());
    let held = match (at.checked_sub(cue), players.single()) {
        (Some(since), Ok(player)) => shown.held(since, player, weapon, gallery.hands.presses),
        _ => Vec::new(),
    };
    let hands = &mut gallery.hands;
    hands.before = std::mem::replace(&mut hands.held, held);
    if hands.held.contains(&GameAction::Attack) && !hands.before.contains(&GameAction::Attack) {
        hands.presses += 1;
    }
}

/// Presses the keys the hands hold, on a frame of the take.
pub(super) fn press_the_keys(
    gallery: Res<Gallery>,
    controls: Res<ControlBindings>,
    real: Res<Time<Real>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    if gallery.live() || real.delta_secs() == 0.0 || gallery.track.at == usize::MAX {
        return;
    }
    let hands = &gallery.hands;
    for (action, key) in hands
        .held
        .iter()
        .filter_map(|action| Some((action, controls.key(*action)?)))
    {
        keys.press(key);
        if hands.before.contains(action) {
            keys.clear_just_pressed(key);
        }
    }
}

/// Holds the hero in the clip on show, over what the game drew them as, and
/// ends the take once it went through.
pub(super) fn hold_the_clip(
    mut gallery: ResMut<Gallery>,
    sheets: Res<SpriteSheets>,
    mut players: Query<(&mut Sprite, &mut AnimatedSprite), With<PlayerBody>>,
) {
    let Act::Clip(clip) = &gallery.act else {
        return;
    };
    let key = format!("{SHEET}{clip}");
    let (Some(sheet), Ok((mut sprite, mut animation))) = (sheets.0.get(&key), players.single_mut())
    else {
        return;
    };
    let at = gallery.track.at;
    set_animation(&mut sprite, &mut animation, &sheets, &key, true);
    let frame = (at as f32 * FRAME_S * sheet.fps + 0.001).floor();
    let frame = usize::try_from(frame as i64).unwrap_or(0) % sheet.frames.max(1);
    animation.hold_frame(&mut sprite, frame);
    let length = sheet.frames as f32 / sheet.fps / FRAME_S;
    let length = usize::try_from(length.round() as i64).unwrap_or(1).max(1);
    if gallery.track.length.is_none() && at + 1 >= length {
        gallery.track.length = Some(length);
    }
}

/// Hurts the hero when the act is about it, and tells when the act is over.
pub(super) fn cue_the_hero(
    mut commands: Commands,
    mut gallery: ResMut<Gallery>,
    data: Res<GameData>,
    (mut session, mut sounds): (ResMut<RunSession>, ResMut<SoundQueue>),
    mut players: Query<(&mut PlayerBody, &Transform)>,
    mut over: Local<Option<usize>>,
) {
    let at = gallery.track.at;
    if at <= 1 {
        *over = None;
    }
    let Ok((mut player, transform)) = players.single_mut() else {
        return;
    };
    let finished = match &gallery.act {
        Act::Hurt | Act::Die => {
            if at == CUE {
                let lethal = gallery.act == Act::Die;
                session.playtest.infinite_health = !lethal;
                session.afterlives = 0;
                // Whatever the chapter makes of the blow, it is enough.
                if lethal {
                    session.health = f32::EPSILON;
                }
                let hurt = combat::wound_the_hero(
                    (&mut commands, &data, &mut session, &mut sounds),
                    (&mut player, transform),
                    1.0,
                );
                if hurt == Hurt::Missed {
                    error!("the hero could not be hurt");
                }
            }
            // The run would end as the dark has shut: the take ends as it does.
            if let Some(dying_s) = player.dying_s {
                let scene = &data.gameplay.moments.death;
                if gallery.track.length.is_none() && dying_s >= scene.iris_from_s + scene.iris_s {
                    gallery.track.length = Some(at);
                }
                return;
            }
            at > CUE + 2 && player.wound_s <= 0.0 && player.action.is_none()
        }
        Act::Move(shown) => {
            at > CUE + shown.asked_for()
                && gallery.hands.held.is_empty()
                && player.grounded
                && player.strike.is_none()
                && player.action.is_none()
                && player.dash_s.is_none()
                && player.pounce.is_none()
                && player.ledge_climb.is_none()
                && player.velocity.x.abs() < 1.0
        }
        _ => return,
    };
    if finished {
        over.get_or_insert(at);
    }
    if gallery.track.length.is_none()
        && (over.is_some_and(|over| at >= over + stage::TAIL) || at >= stage::LONGEST)
    {
        gallery.track.length = Some(at);
    }
}

/// What the hero is at.
pub(super) fn beat(player: &PlayerBody) -> Beat {
    let moving = player.velocity.x.abs() > MOVING_SPEED_THRESHOLD;
    match player.action {
        _ if player.dying_s.is_some() => Beat::Down,
        Some(PlayerAction::Hit) => Beat::Hurt,
        _ if player.dash_s.is_some() || player.pounce.is_some() => Beat::Dash,
        _ if player.slamming => Beat::Strike,
        _ if player
            .strike
            .is_some_and(|strike| strike.contact_in_s > 0.0) =>
        {
            Beat::WindUp
        }
        Some(PlayerAction::Strike { .. } | PlayerAction::Slam { .. }) => Beat::Recover,
        Some(PlayerAction::Release) => Beat::Strike,
        Some(PlayerAction::Land) => Beat::Recover,
        _ if player.attack_held_s.is_some_and(|held_s| held_s > 0.0) => Beat::WindUp,
        _ if player.ledge_climb.is_some() => Beat::Move,
        _ if !player.grounded => Beat::Air,
        _ if moving => Beat::Move,
        _ => Beat::Idle,
    }
}

/// The same, before the stage is set.
pub(super) fn dress(gallery: Res<Gallery>, data: Res<GameData>, mut session: ResMut<RunSession>) {
    equip(&gallery, &data, &mut session);
}

/// Gives the hero of the run what the subject on show holds: its weapon, its
/// dust, and every technique, or puts back what they came with.
pub(super) fn equip(gallery: &Gallery, data: &GameData, session: &mut RunSession) {
    let Subject::Hero(weapon) = &gallery.subject else {
        let new = RunSession::default();
        session.weapon = None;
        session.owned_bonuses.clear();
        session.dust_units = new.dust_units;
        return;
    };
    session.weapon.clone_from(weapon);
    let techniques = data
        .bonuses
        .bonuses
        .iter()
        // The first of each: an upgrade changes the move it is of.
        .filter(|bonus| bonus.family == BonusFamily::Technique)
        .map(|bonus| bonus.id.clone())
        .filter(|id| matches!(&**id, "grab" | "pounce" | "dash_strike" | "double_jump"))
        .collect::<BTreeSet<_>>();
    session.grant_bought_bonuses(data, &techniques);
    session.dust_units = MOST_ARMOR;
    let least = match gallery.act {
        Act::Move(shown) => shown.dust_units(),
        _ => 0,
    };
    session.dust = f32::from(gallery.armor.max(least)) * data.gameplay.dust.unit;
}

/// Stands `body` there to be struck: it neither falls nor strikes back.
pub(super) fn ready_the_dummy(body: &mut EnemyBody) {
    body.attack_cooldown = stage::NEVER_S;
    body.max_health = DUMMY_HEALTH;
    body.health = DUMMY_HEALTH;
    body.armor = 0;
}
