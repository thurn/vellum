// Generated from the card store by `just card header`: notes go below the end marker.
//! Wojek Halberdiers {R}{W}
//! Creature — Human Soldier, 3/2
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gains
//! first strike until end of turn.
// End of the generated card header.
// Provisional (unread 090fccd255d1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WojekHalberdiers
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
