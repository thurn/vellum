//! "Each player may attack only the nearest opponent in the last chosen direction and planeswalkers
//! controlled by that opponent." ([`vellum_card::Governed::AttackNearest`]): a restriction on the
//! declaration of attackers (see CR 508.1c). The nearest opponent is found from the attacking
//! player's own seat as attackers are declared, so when a player leaves the game the next one in
//! that direction takes their place.
//!
//! Implements: none. The combat module declares the rules of declaring attackers (CR 508.1).

use vellum_card::{ChosenKind, Governed, RuleChange, SeatDirection};
use vellum_kernel::chosen::ChosenValue;

use super::attackable::Barred;
use crate::PlayerSet;
use crate::card::Types;
use crate::continuous::{rule_change, start};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Continuous, Duration, RuleId, RuleKind, Rules, State, Subject};
use crate::table::GameTable;

/// The limits on whom a creature may attack that name a direction ([`limit`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttackLimit<S> {
    /// The permanents whose abilities set those limits.
    pub by: Vec<S>,
    /// Whether they leave the creature no opponent it may attack.
    pub everyone: bool,
}

/// Whether the nearest opponent that the rule change `id` names is the one to the left, or to the
/// right, if it names one: "the last chosen direction" is the one the permanent in `source` chose
/// last, and before its first choice there is none (see CR 608.2d).
fn goes_left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    id: RuleId,
    source: Option<L::Slot>,
) -> Option<bool> {
    let Governed::AttackNearest(direction) = t.rule(id).what else {
        return None;
    };
    match direction {
        SeatDirection::Left => Some(true),
        SeatDirection::Right => Some(false),
        SeatDirection::Chosen => {
            Some(s.chosen_of(source?, ChosenKind::Direction)? == ChosenValue::Direction(0))
        }
    }
}

/// Adds to `barred` everyone but the nearest opponent in each direction that a rule change names for
/// the controller of the creature in `slot`, with their planeswalkers, and every battle. `of_kind`
/// are the game's rule changes that keep creatures from attacking some players, and a game with none
/// that names a direction asks nothing more. Two that name different opponents bar them all.
#[inline]
pub(super) fn bar_all_but_nearest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
    barred: &mut Barred,
) {
    if (of_kind.iter()).any(|id| matches!(t.rule(id).what, Governed::AttackNearest(_))) {
        bar_in_force(s, t, slot, of_kind, barred);
    }
}

#[cold]
#[inline(never)]
fn bar_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
    barred: &mut Barred,
) {
    let player = s.controller(slot);
    in_force(s, t, player, of_kind, |left, _| {
        bar_others(s, player, left, barred);
    });
}

/// Calls `limit` for each limit on whom `player` may attack that is in force, with whether its
/// direction is left and the permanent whose ability it is, if that is known.
fn in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    of_kind: Rules,
    mut limit: impl FnMut(bool, Option<L::Slot>),
) {
    // The effects that began, in that order, each with the permanent whose ability it was. "The last
    // chosen direction" is the one chosen last for that permanent, for all of its effects.
    let started = || {
        s.started_group_rules(player, of_kind)
            .filter_map(|(id, _, source)| Some((goes_left(s, t, id, None)?, source)))
    };
    for (place, (left, source)) in started().enumerate() {
        let chosen_again =
            source.is_some() && started().skip(place + 1).any(|(_, later)| later == source);
        if !chosen_again {
            // A source that has left the battlefield still limits, but there is none to name.
            let source = source.and_then(|source| s.permanent(source));
            limit(left, source.map(vellum_kernel::reference::Permanent::slot));
        }
    }
    for (source, id, you) in rule_change::makers(s, t, RuleKind::CantAttackYou) {
        if let Some(left) = goes_left(s, t, id, Some(source))
            && is_for(&t.rule(id).players, player, you)
        {
            limit(left, Some(source));
        }
    }
}

/// The direction limits that keep the creature in `slot` from attacking someone it otherwise
/// might (see CR 508.1c): "The active player checks each creature they control to see whether
/// it's affected by any restrictions (effects that say a creature can't attack, or that it can't
/// attack unless some condition is met)." None if no limit bars an opponent or a battle.
pub(crate) fn limit<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<AttackLimit<L::Slot>> {
    let of_kind = t.rules_of(RuleKind::CantAttackYou);
    if !(of_kind.iter()).any(|id| matches!(t.rule(id).what, Governed::AttackNearest(_))) {
        return None;
    }
    let player = s.controller(slot);
    let mut barred = Barred::default();
    let mut by = Vec::new();
    in_force(s, t, player, of_kind, |left, source| {
        bar_others(s, player, left, &mut barred);
        by.extend(source);
    });
    let opponents = s.opponents_of(player);
    let everyone = (opponents.in_seat_order()).all(|seat| barred.players.contains(seat));
    let someone = (opponents.in_seat_order()).any(|seat| barred.players.contains(seat));
    let battle = !barred.protectors.is_empty()
        && (s.permanents_with_derived()).any(|(_, d)| d.types.contains(Types::BATTLE));
    (!by.is_empty() && (someone || battle)).then_some(AttackLimit { by, everyone })
}

/// Adds to `barred` what `player` can't attack while they may attack only the nearest opponent in
/// one direction, the left or the right, and that opponent's planeswalkers.
fn bar_others<L: Layout>(s: &State<L>, player: Seat, left: bool, barred: &mut Barred) {
    let opponents = s.opponents_of(player);
    let nearest = s.seated_beside(player, left);
    for opponent in opponents.in_seat_order() {
        if Some(opponent) != nearest {
            barred.players.insert(opponent);
        }
        barred.protectors.insert(opponent);
    }
}

/// Starts the restriction `rule` on each of `players`, kept beside the permanent whose ability it is,
/// so that a later choice for the same permanent is the last chosen direction for both effects. An
/// ability with no source keeps none.
#[cold]
#[inline(never)]
pub(crate) fn begin<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    players: PlayerSet,
    duration: Duration,
) -> Result<(), Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let source = run.resolution().source();
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let change = source.map_or(Continuous::Rule(Subject::Player(player), id), |source| {
            Continuous::PlayerRuleWith(player, id, source)
        });
        start(game, resolution, change, duration)?;
    }
    Ok(())
}
