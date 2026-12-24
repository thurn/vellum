// Generated from the card store by `just card header`: notes go below the end marker.
//! Patrol Hound {1}{W}
//! Creature — Dog, 2/2
//!
//! Discard a card: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 5f4036900fac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatrolHound
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
