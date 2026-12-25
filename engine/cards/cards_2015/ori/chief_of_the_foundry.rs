// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief of the Foundry {3}
//! Artifact Creature — Construct, 2/3
//!
//! Other artifact creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 08e5fa918032, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChiefOfTheFoundry
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
