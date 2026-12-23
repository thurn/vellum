//! Spells whose modes have costs: the modes chosen must leave both their targets and their
//! total cost legal.
//!
//! Implements: none. Checks mode choices; the parent module owns the rules.

use crate::decision::Refusal;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::super::targets::Itself;
use super::Situation;

/// The targets and the total cost must be legal for the same selection (see CR 700.2a
/// and see CR 601.2f). Each candidate uses the same cached funds and spell cost changes
/// as the other casts considered in this priority decision.
#[cold]
#[inline(never)]
pub(super) fn costed_refusal<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    itself: Itself<L>,
    modal: &vellum_card::Modal,
    mut check: impl FnMut(vellum_card::ModePicks) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    use super::super::modal::{can_finish, legal_modes, mode_bounds};
    let (min, _) = mode_bounds(s, t, modal, now.player, itself);
    let legal = if TARGETS {
        legal_modes(s, t, modal, now.player, itself, 0, None)
    } else {
        u8::MAX >> (8 - modal.modes.len())
    };
    let mut refusal = Some(Refusal::Target);
    let payable = can_finish(
        modal,
        vellum_card::ModePicks::default(),
        legal,
        min,
        &mut |picks| match check(picks) {
            None => Ok(true),
            Some(why) => {
                refusal = Some(why);
                Ok(false)
            }
        },
    )
    .expect("a refusal records overflow on the situation");
    if payable { None } else { refusal }
}
