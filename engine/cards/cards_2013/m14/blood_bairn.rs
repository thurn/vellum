// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Bairn {2}{B}
//! Creature — Vampire, 2/2
//!
//! Sacrifice another creature: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread bedc28837ecf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodBairn
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
