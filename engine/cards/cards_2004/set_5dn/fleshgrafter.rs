// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshgrafter {2}{B}
//! Creature — Human Warrior, 2/2
//!
//! Discard an artifact card: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread f9c4d585386e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fleshgrafter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
