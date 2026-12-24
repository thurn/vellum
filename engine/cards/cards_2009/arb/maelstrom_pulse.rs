// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Pulse {1}{B}{G}
//! Sorcery
//!
//! Destroy target nonland permanent and all other permanents with the same name as that permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const OTHERS: Objects = Objects::Other(&permanents(Filter::SameNameAs(&THAT)));

pub static CARD: CardDef = Printed::MaelstromPulse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&destroy(Objects::And(&THAT, &OTHERS)))])
    .card();
