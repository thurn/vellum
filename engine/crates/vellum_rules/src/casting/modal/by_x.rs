//! The modes of a spell whose X decides whether their targets can be chosen, as "Destroy X target
//! artifacts" and "exile target creature with mana value X or less" do. They are chosen before X
//! ([CR 601.2b]), as are those of a spell that a permanent has protection from with some X only, so a mode is offered where some X leaves it targets and a cost that can be paid:
//! "If the spell is modal, the player announces the mode choice (see rule 700.2)."
//!
//! Implements: none. Finds the modes its parent offers.
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b

use vellum_card::{Castings, Face, Modal, ModePicks};

use crate::casting::costs::announces_x;
use crate::casting::targets::{
    Itself,
    x::{least_is_cheapest, reads_x},
};
use crate::casting::x_options::x_options_with;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{Casting, StackEntry, State};
use crate::table::{Capability, GameTable};

use super::legality::modes_with;
use super::{can_finish, entwines, every_mode, mode_bounds, most_tried, payable_modes};

/// The modes of `modal` that may follow `picks` with some X still legal and payable once as many
/// modes as `bounds` asks for are chosen, a bit for each. None for a spell with no such X to
/// announce, whose modes the parent finds.
#[inline]
pub(super) fn offered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    modal: &Modal,
    picks: ModePicks,
    bounds: (u8, u8),
) -> Result<Option<u8>, Full> {
    let filled = t.can(Capability::XTargets) && modal.filled_by_x();
    let protected = reads_x(s, t, &Itself::top(entry));
    if !(filled || protected) || !announces_x(t, entry, c.free()) {
        return Ok(None);
    }
    offered_before_x(s, t, c, modal, picks, bounds, protected).map(Some)
}

#[cold]
#[inline(never)]
fn offered_before_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    modal: &Modal,
    picks: ModePicks,
    bounds: (u8, u8),
    protected: bool,
) -> Result<u8, Full> {
    let itself = Itself::top(super::top(s));
    let legal = modes_with(s, t, modal, c.player, itself, 0, None, true);
    let least_is_cheapest = least_is_cheapest(t);
    payable_modes(modal, picks, legal, bounds, |picks| {
        // The spell began to be cast because its least X can be paid for.
        let least_will_do = least_is_cheapest && !protected && !modal.picks_filled_by_x(picks);
        Ok(least_will_do || some_x(s, t, c, picks)?)
    })
}

/// Whether some X can be announced for the spell on top of the stack with the modes `picks`.
#[cold]
#[inline(never)]
pub(super) fn some_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    picks: ModePicks,
) -> Result<bool, Full> {
    Ok(!x_options_with(s, t, c, picks, true)?.is_empty())
}

/// Whether `pays` accepts some complete choice of modes for the spell `face` cast with `costs`,
/// whose X is not announced yet: every mode of an entwined spell (see CR 702.42a). A mode whose
/// targets don't depend on X must have them.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn some_complete<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    face: &Face,
    costs: Castings,
    player: Seat,
    itself: Itself<L>,
    pays: &mut dyn FnMut(ModePicks) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let (min, max) = if entwines(face, costs) {
        (every_mode(modal), every_mode(modal))
    } else {
        mode_bounds(s, t, modal, player, itself)
    };
    let bounds = (min, most_tried(t, min, max));
    let legal = modes_with(s, t, modal, player, itself, 0, None, true);
    can_finish(modal, ModePicks::default(), legal, bounds, &mut |picks| {
        pays(picks)
    })
}
