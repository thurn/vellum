//! "If [this creature] would enter and it wasn't cast or no mana was spent to cast it, exile it
//! instead" ([`Replaced::ThisEntersUnpaid`]): a self-replacement of the object's own entry (see CR
//! 614.12), read of the face it would have on the battlefield, so of the card it enters as a copy
//! of and not of its own.
//!
//! Implements: none. Finds the entering object's replacement for its grandparent module.

use crate::card::{AbilityIx, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AbilityMask, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::query::Copiable;

use super::Move;

/// Whether a move to `to` may meet such an ability: one AND on the game's table in a game with no
/// card that has one.
#[inline]
pub(crate) fn may_enter_unpaid(t: &GameTable, to: Zone) -> bool {
    to == Zone::Battlefield && t.can(Capability::EntersUnlessPaid)
}

/// The replacement of the entry that `proposal` makes, if the object, with the face it would enter
/// with and as a copy of `copied` if it chose something to copy, asks for mana and none was spent
/// on it, or it was not cast at all. An ability it would not have on the battlefield replaces
/// nothing ([`layers::lost_entering`]). A face-down permanent has no abilities (see CR 708.2a).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "an entering object has the abilities of the face it would enter with"
)]
pub(crate) fn unpaid_destination<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    proposal: &Move<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<(ObjectAbility, Zone)>, Full> {
    let Move {
        slot, entry, cast, ..
    } = *proposal;
    if cast && s.mana_spent(slot) > 0 {
        return Ok(None);
    }
    let what = copied.unwrap_or_else(|| s.copiable(slot).turned(t, entry.face));
    let face = what.face(t);
    for (i, ability) in (0u8..).zip(face.abilities) {
        let Some(&Replacement {
            replaces: Replaced::ThisEntersUnpaid,
            rewrite: Rewrite::ToZone(instead),
        }) = ability.replacement()
        else {
            continue;
        };
        if layers::lost_entering(s, t, slot, entry, face, copied)?.contains(AbilityIx::new(i)) {
            continue;
        }
        crate::coverage::hit(ability);
        return Ok(Some((ObjectAbility::own(i), instead)));
    }
    Ok(None)
}
