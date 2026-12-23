// Generated from the card store by `just card header`: notes go below the end marker.
//! Sold Out {3}{B}
//! Instant
//!
//! Exile target creature. If it was dealt damage this turn, create a Clue token. (It's an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::SoldOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Is(target(), Filter::DealtDamageThisTurn),
                &create_tokens(you(), &CLUE, 1),
            ),
        ]))])
    .card()
    .creating(&[&CLUE]);
