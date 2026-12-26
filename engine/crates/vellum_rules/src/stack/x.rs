//! Changing the X of a spell on the stack.
//!
//! Implements: none. Carries out [`StackEffect::DoubleX`] under the rules of X (see CR 107.3).
//!
//! [`StackEffect::DoubleX`]: vellum_card::StackEffect::DoubleX

use vellum_card::Objects;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// [`StackEffect::DoubleX`](vellum_card::StackEffect::DoubleX): "double the value of X" of each
/// spell `spells` names that is still on the stack. One that was countered or has resolved is a
/// new object where it went (see CR 400.7), and nothing happens to it. The value changes only
/// now, so an ability that reads the spell's X and has resolved already read the old one. The
/// outcome is the spells whose X changed.
#[cold]
#[inline(never)]
pub(super) fn double_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut left = run.scene().objects(spells);
    let mut changed = Bitboard::EMPTY;
    let state = &mut *run.game().state;
    while let Some(slot) = left.min(|slot| slot) {
        left.remove(slot);
        if let Some(spell) = state.spell(state.object_ref(slot))
            && state.double_x(spell)?
        {
            changed.insert(slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), changed))
}
