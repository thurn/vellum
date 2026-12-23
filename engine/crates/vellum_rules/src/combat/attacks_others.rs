//! Requirements that a player's effect makes of every creature a filter accepts
//! ([`Governed::AttacksOthersIfAble`]), as "Until your next turn, each creature attacks each
//! combat if able and attacks a player other than you if able." says. Each effect makes two
//! requirements of each creature ([CR 508.1d]): "If the number of requirements that are being
//! obeyed is fewer than the maximum possible number of requirements that could be obeyed
//! without disobeying any restrictions, the declaration of attackers is illegal." Attacking
//! anything obeys the first, and only attacking a player other than the one whose effect it is
//! obeys the second.
//!
//! The effect is on that player and names no creature, so a creature that enters after it
//! started has the requirements too. Every function here is out of line and asked only in a
//! game with a card that says it ([`RuleKind::AttacksOthers`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use vellum_card::{Governed, Objects, Words};
use vellum_kernel::effects::{Affects, Payload};

use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// How many effects of `player` require the creature in `slot` to attack a player other than
/// `player`.
fn of_player<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, player: Seat) -> u32 {
    let active = s
        .rules_for(player)
        .common(t.rules_of(RuleKind::AttacksOthers));
    if active.is_empty() {
        return 0;
    }
    let mut count = 0;
    for effect in s.effects() {
        let Payload::Rule(id) = effect.payload else {
            continue;
        };
        if active.contains(id)
            && effect.affected == Affects::Player(player)
            && let Governed::AttacksOthersIfAble(Objects::All { filter, .. }) = t.rule(id).what
            && filter.matches(s, t, slot, player, &Words::NONE)
        {
            count += 1;
        }
    }
    count
}

/// How many effects make the two requirements of the creature in `slot`: as many as the
/// requirements that attacking anything obeys.
#[cold]
#[inline(never)]
fn count_all<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    s.players()
        .in_seat_order()
        .map(|p| of_player(s, t, slot, p))
        .sum()
}

/// [`count_all`], after one test in a game with no card that says it.
#[inline]
pub(crate) fn count<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    if t.rules_of(RuleKind::AttacksOthers).is_empty() {
        0
    } else {
        count_all(s, t, slot)
    }
}

/// How many of the requirements to attack a player other than an effect's own the creature in
/// `slot` obeys by attacking `player`: those of every other player's effects.
#[inline]
pub(crate) fn obeyed_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> u32 {
    if t.rules_of(RuleKind::AttacksOthers).is_empty() {
        0
    } else {
        count_all(s, t, slot) - of_player(s, t, slot, player)
    }
}
