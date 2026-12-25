// Generated from the card store by `just card header`: notes go below the end marker.
//! Attunement {2}{U}
//! Enchantment
//!
//! Return this enchantment to its owner's hand: Draw three cards, then discard four cards.
// End of the generated card header.
// Provisional (unread d5f7c3428d91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Attunement
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::RETURN_THIS]))
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[draw(you(), 3), discard(you(), 4)]))],
    )
    .card();
