//! The combat damage of one source to one recipient.
//!
//! Implements: none. Deals damage as its parent module does.

use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Gained, Recipient, dealt_gaining, dealt_stacked, tokens_of};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::Preventable;
use crate::replacement::Prevented;
use crate::replacement::event::Dealers;
use crate::state::ObjectRef;

/// Deals the combat damage one source assigned to one recipient: [`dealt_gaining`]'s, or for a
/// stack of `mult` tokens [`dealt_stacked`]'s. Returns which of those tokens dealt it
/// too. With `keeps_lifelink` the caller gains the life.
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
) -> Result<(Gained<L>, Dealers<L>), Full> {
    let gained = match (L::Multiplicity::SUPPORTED && mult > 1, keeps_lifelink) {
        (true, false) => {
            return dealt_stacked::<L, true>(game, source, to, amount, mult, true, was, together);
        }
        (true, true) => {
            return dealt_stacked::<L, false>(game, source, to, amount, mult, true, was, together);
        }
        (false, false) => dealt_gaining::<L, true>(
            game,
            source,
            to,
            amount,
            true,
            Preventable::Yes,
            was,
            together,
        ),
        (false, true) => dealt_gaining::<L, false>(
            game,
            source,
            to,
            amount,
            true,
            Preventable::Yes,
            was,
            together,
        ),
    };
    Ok((gained?, Dealers::ONE))
}

/// Deals the `amount` of combat damage that all the tokens of the stack `source` deal to `to`, an
/// equal share each, and returns how much was dealt.
#[cold]
#[inline(never)]
pub(super) fn deal_evenly<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<L::Count, Full> {
    let tokens = tokens_of(game.state(), source);
    debug_assert_eq!(amount.to_u64() % tokens, 0, "each token deals as much");
    let each = L::Count::try_from_u64(amount.to_u64() / tokens).ok_or_else(Full::here)?;
    let (gained, _) = dealt_stacked::<L, true>(game, source, to, each, tokens, true, false, None)?;
    Ok(gained.0)
}
