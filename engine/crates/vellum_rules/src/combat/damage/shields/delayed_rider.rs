//! The rider of a shield that waits for the next end step.
//!
//! Implements: none. The parent module begins the shield.

use vellum_card::{AbilityIx, Recipients, Types};

use crate::interpret::Run;
use crate::layout::Layout;

/// The `then` of a shield on `to`, and whether it is one that delays. "If it's a creature, put a
/// counter on it ... at the beginning of the next end step" is read as the spell resolves, so such
/// a shield on anything else has no rider.
#[cold]
#[inline(never)]
pub(super) fn of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    then: Option<AbilityIx>,
) -> (Option<AbilityIx>, bool) {
    let delays = then.is_some_and(|ability| {
        let (game, resolution) = run.resolving();
        let (card, face, _) = resolution.text();
        game.table.def(card).delays_prevented(face, ability)
    });
    if !delays {
        return (then, false);
    }
    let (Recipients::Permanents(objects) | Recipients::Both(_, objects)) = to else {
        return (None, false);
    };
    let permanents = run.permanents(objects).slots();
    let (state, table) = (run.state(), run.scene().t);
    let creature = !permanents
        .filter(|slot| state.types(table, slot).contains(Types::CREATURE))
        .is_empty();
    (then.filter(|_| creature), creature)
}
