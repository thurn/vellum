//! A spell whose least X leaves it no legal target that can be paid for, because the only
//! permanents it could target have protection from the mana value it would have (see CR 202.3e): it
//! can be cast if a larger X leaves it one.
//!
//! Implements: none. Finds a legal X for its parent's checks.

use crate::card::{Castings, Face};
use crate::continuous::rule_change::CastProbe;
use crate::continuous::spell_cost::Raise;
use crate::decision::Refusal;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::From;
use super::super::targets::{Itself, x::XTargets};
use super::super::{graveyard, modal, parts, timing};

/// Why the spell `itself`, whose targets can't be chosen with the least X it may announce, can't be
/// cast with a larger one either, or none if it can. `refused` says why the cost with an X, and
/// what the targets add to it, can't be paid. Where X is not announced, `least` is none.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, reason = "the parts of one cast")]
pub(super) fn refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face, costs, from): (L::Slot, &Face, Castings, From),
    itself: Itself<L>,
    least: Option<u8>,
    probe: &CastProbe,
    refused: &mut dyn FnMut(u64, Raise) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    let Some(least) = least else {
        return Some(Refusal::Target);
    };
    let Some(targets) = XTargets::beside_protection(s, t, face, costs, player, itself) else {
        return Some(Refusal::Target);
    };
    // What else X decides once the spell is on the stack, which the least X was checked for.
    let flash_max =
        if t.can(Capability::FlashConditions) && !matches!(from, From::Resolution { .. }) {
            timing::flash_x_max(s, t, player, slot, face, 0)
        } else {
            None
        };
    let from_graveyard =
        |x| graveyard::allows(s, t, player, slot, face, u8::try_from(x).unwrap_or(u8::MAX));
    let permitted = s.object(slot).zone() == Zone::Graveyard && from_graveyard(u64::from(least));
    targets.refusal(least, probe, &mut |x, raise| {
        if flash_max.is_some_and(|max| x > max.into()) || permitted && !from_graveyard(x) {
            return Some(Refusal::Timing { by: None });
        }
        if t.can(Capability::ModalSpells)
            && modal::entwine_refused(s, t, face, costs, player, itself.announcing(x))
        {
            return Some(Refusal::Target);
        }
        match parts::x_payable(s, t, player, slot, face, costs, x) {
            Ok(true) => refused(x, raise),
            Ok(false) => Some(Refusal::Cost),
            Err(_) => {
                probe.mark_incomplete();
                Some(Refusal::Cost)
            }
        }
    })
}

/// Whether the counters that a casting option in `costs` removes from among permanents allow
/// `least` as X.
#[inline]
pub(super) fn counters_cover<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    least: u8,
) -> bool {
    least == 0 || costs.is_empty() || {
        let words = s.words_as_spell(slot);
        parts::among_counters_x_covers(s, t, player, slot, face, costs, words, least.into())
    }
}
