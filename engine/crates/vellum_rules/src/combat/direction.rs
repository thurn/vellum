//! "Each player may attack only the nearest opponent in the last chosen direction and planeswalkers
//! controlled by that opponent." ([`vellum_card::Governed::AttackNearest`]): a restriction on the
//! declaration of attackers (see CR 508.1c). The nearest opponent is found from the attacking
//! player's own seat as attackers are declared, so when a player leaves the game the next one in
//! that direction takes their place.
//!
//! Implements: none. The combat module declares the rules of declaring attackers (CR 508.1).

use vellum_card::{Governed, RuleChange, SeatDirection};

use super::attackable::Barred;
use crate::PlayerSet;
use crate::continuous::{rule_change, start};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Continuous, Duration, RuleId, RuleKind, Rules, State, Subject};
use crate::table::GameTable;

/// The direction that the rule change `id` names, if it is one of these.
fn direction(t: &GameTable, id: RuleId) -> Option<SeatDirection> {
    if let Governed::AttackNearest(direction) = t.rule(id).what {
        Some(direction)
    } else {
        None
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
    if of_kind.iter().any(|id| direction(t, id).is_some()) {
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
    // The effects that began, in that order, each with the permanent whose ability it was. "The last
    // chosen direction" is the one chosen last for that permanent, for all of its effects.
    let started = || {
        s.started_group_rules(player, of_kind)
            .filter_map(|(id, _, source)| Some((direction(t, id)?, source)))
    };
    for (place, (direction, source)) in started().enumerate() {
        let chosen_again =
            source.is_some() && started().skip(place + 1).any(|(_, later)| later == source);
        if !chosen_again {
            bar_others(s, player, direction, barred);
        }
    }
    for (_, id, you) in rule_change::makers(s, t, RuleKind::CantAttackYou) {
        if let Some(direction) = direction(t, id)
            && is_for(&t.rule(id).players, player, you)
        {
            bar_others(s, player, direction, barred);
        }
    }
}

/// Adds to `barred` what `player` can't attack while they may attack only the nearest opponent in
/// `direction` and that opponent's planeswalkers.
fn bar_others<L: Layout>(
    s: &State<L>,
    player: Seat,
    direction: SeatDirection,
    barred: &mut Barred,
) {
    let opponents = s.opponents_of(player);
    let mut in_order = s.players_in_turn_order_from(player, opponents);
    let nearest = match direction {
        SeatDirection::Left => in_order.next(),
        SeatDirection::Right => in_order.last(),
    };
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
