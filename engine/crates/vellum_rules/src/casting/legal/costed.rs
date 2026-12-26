//! Spells whose modes have costs: the modes chosen must leave both their targets and their
//! total cost legal. Also whether a modal activated ability has enough modes with legal targets.
//!
//! Implements: none. Checks mode choices; the parent module owns the rules.

use crate::card::ObjectAbility;
use crate::decision::Refusal;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

use super::super::targets::Itself;
use super::super::timing::activated;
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
    use super::super::modal::{can_finish, legal_modes, mode_bounds, most_tried};
    let (min, max) = mode_bounds(s, t, modal, now.player, itself);
    let max = if TARGETS {
        most_tried(t, min, max)
    } else {
        min
    };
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
        (min, max),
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

/// Whether `player` can choose as many modes of `modal`, the activated `ability` of the object
/// `source`, as it says, each with legal targets (see [CR 700.2a]): "If one of the modes would be illegal (due
/// to an inability to choose legal targets, for example), that mode can’t be chosen." An ability
/// with too few such modes can't be activated. One that says "choose one that hasn't been chosen"
/// has none of the modes its source remembers.
///
/// [CR 700.2a]: https://yawgatog.com/resources/magic-rules/#R7002a
#[cold]
#[inline(never)]
pub(super) fn modes_targetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &vellum_card::Modal,
    player: Seat,
    source: ObjectRef<L>,
    ability: ObjectAbility,
) -> bool {
    use super::super::modal::{can_finish, legal_modes, mode_bounds};
    let itself = Itself::default();
    let (min, _) = mode_bounds(s, t, modal, player, itself);
    let mut legal = legal_modes(s, t, modal, player, itself, 0, Some(source));
    if modal.choose.unchosen
        && let Some((_, index)) = activated(s, t, source.slot, ability)
    {
        legal &= !s.modes_chosen_of(source, index.into(), modal.choose.this_turn);
    }
    let none = vellum_card::ModePicks::default();
    can_finish(modal, none, legal, (min, min), &mut |_| Ok(true)).unwrap_or(false)
}
