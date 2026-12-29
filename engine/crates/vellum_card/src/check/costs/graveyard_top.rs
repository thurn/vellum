//! What "exile the top [kind of] card of your graveyard" may ask for.

use super::{Checked, Malformed};
use crate::filter::Filter;

/// Whether a [`crate::CostPart::ExileTopOfGraveyard`] takes at least one card, of any kind or of a
/// card type or color.
pub(super) const fn top_of_graveyard(count: u8, filter: &Filter) -> Checked {
    if count == 0 {
        return Err(Malformed::Cost);
    }
    if matches!(
        filter,
        Filter::Any | Filter::Types(_) | Filter::ColorWords(_)
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "the top card of a graveyard of a kind that is not a type or color",
        ))
    }
}
