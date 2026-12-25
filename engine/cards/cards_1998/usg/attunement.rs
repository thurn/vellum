// Generated from the card store by `just card header`: notes go below the end marker.
//! Attunement {2}{U}
//! Enchantment
//!
//! Return this enchantment to its owner's hand: Draw three cards, then discard four cards.
// End of the generated card header.
// Provisional (unread cd03492ec36c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Attunement
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::RETURN_THIS]))
            .effect(&sequence(&[draw(you(), 3), discard(you(), 4)]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
