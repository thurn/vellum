// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartel Aristocrat {W}{B}
//! Creature — Human Advisor, 2/2
//!
//! Sacrifice another creature: This creature gains protection from the color of your choice until
//! end of turn.
// End of the generated card header.
// Provisional (unread b22c34264ccf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CartelAristocrat
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
