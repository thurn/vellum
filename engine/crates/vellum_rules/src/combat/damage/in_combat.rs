//! The combat damage of one source to one recipient.
//!
//! Implements: none. Deals damage as its parent module does.

use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{Gained, Recipient, dealt_gaining, dealt_stacked};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::Prevented;
use crate::state::ObjectRef;

/// Deals the combat damage one source assigned to one recipient: [`dealt_gaining`]'s, or for a
/// stack of `mult` tokens [`dealt_stacked`]'s. With `keeps_lifelink` the caller gains the life.
#[inline]
#[allow(clippy::too_many_arguments, reason = "the parts of one damage event")]
pub(crate) fn dealt_in_combat<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    mult: u64,
    keeps_lifelink: bool,
    was: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<Gained<L>, Full> {
    match (L::Multiplicity::SUPPORTED && mult > 1, keeps_lifelink) {
        (true, false) => {
            dealt_stacked::<L, true>(game, source, to, amount, mult, true, was, together)
        }
        (true, true) => {
            dealt_stacked::<L, false>(game, source, to, amount, mult, true, was, together)
        }
        (false, false) => {
            dealt_gaining::<L, true>(game, source, to, amount, true, true, was, together)
        }
        (false, true) => {
            dealt_gaining::<L, false>(game, source, to, amount, true, true, was, together)
        }
    }
}
