// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychatog {1}{U}{B}
//! Creature — Atog, 1/2
//!
//! Discard a card: This creature gets +1/+1 until end of turn.
//! Exile two cards from your graveyard: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 18cdffc3f4bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Psychatog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::exile(
            2,
            Zone::Graveyard,
            Filter::Any,
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
