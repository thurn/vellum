// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarcatog {1}{B}{R}
//! Creature — Atog, 1/2
//!
//! Exile two cards from your graveyard: This creature gets +1/+1 until end of turn.
//! Sacrifice an artifact: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 3990f4e6f8c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sarcatog
    .abilities(&[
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
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
