//! Paying to ignore the effect of a permanent's static ability, as "Any player may pay {2} for that
//! player to ignore this effect until end of turn." says ([`Ability::pay_to_ignore`]).
//!
//! See [CR 116.2d]: "Some effects from static abilities allow a player to take an action to ignore
//! the effect from that ability for a duration. Doing so is a special action. A player can take
//! such an action any time they have priority."
//!
//! It is written as an ability of the permanent, but it is no activated ability, so what stops
//! those, such as split second, doesn't stop it, and any player may take it whoever controls the
//! permanent. So the scans for activated abilities pass over it, and the priority decision asks
//! this module for it. The machine that pays for activations pays its cost, and
//! [`super::special::take`] carries it out. What it leaves is an entry of the Effects store on the
//! permanent with the seat of the player ([`vellum_card::IGNORED`]), which [`ignores`] reads.
//!
//! Implements: none. The special actions module implements the action.
//!
//! [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d

use crate::bitboard::Bitboard;
use crate::card::{Ability, ObjectAbility};
use crate::casting::{Failure, special_action_failure};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::layout::Queue as _;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Appends the effects of permanents that `player`, who has priority, can pay to ignore now. One
/// test in a game with no card that has such an effect.
#[inline]
pub(crate) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::Ignored).is_empty() {
        return Ok(());
    }
    payable(s, t, player, out)
}

#[cold]
#[inline(never)]
fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let offers = |slot| {
        (s.abilities(t, slot)).any(|(_, a)| a.is_special_action_of_a_permanent())
            && !ignores(s, t, slot, player)
    };
    let permanents: Bitboard<L::Slot> = (s.permanents_with_derived())
        .map(|(slot, _)| slot)
        .filter(|&slot| offers(slot))
        .collect();
    Candidates::<L>::extend_options(out, collapse(s, permanents), |out, slot| {
        for (ability, a) in s.abilities(t, slot) {
            if a.is_special_action_of_a_permanent()
                && failure(s, t, player, slot, ability, a)?.is_none()
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        Ok(())
    })
}

/// Why `player`, who has priority, isn't offered the special action `a` of the permanent in `slot`,
/// if they aren't. Paying again to ignore an effect the player ignores already is legal but does
/// nothing, so it is not offered.
pub(crate) fn failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Result<Option<Failure>, Full> {
    if ignores(s, t, slot, player) {
        return Ok(Some(Failure::Limit));
    }
    if a.is_pay_to_ignore_as_enchanted() && host_controller(s, slot) != Some(player) {
        return Ok(Some(Failure::Limit));
    }
    special_action_failure(s, t, player, slot, ability, a)
}

/// Whether `player` ignores the effect of the static ability of the permanent in `slot` now.
pub(crate) fn ignores<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, player: Seat) -> bool {
    let ignored = t.rules_of(RuleKind::Ignored);
    !ignored.is_empty()
        && (s.object_rule_numbers(s.object_ref(slot), ignored))
            .any(|seat| usize::try_from(seat) == Ok(player.index()))
}

/// Who controls what the permanent in `slot` is attached to, if it is attached to a permanent.
pub(crate) fn host_controller<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Seat> {
    (s.object(slot).attached_to()).map(|host| s.controller(host))
}
