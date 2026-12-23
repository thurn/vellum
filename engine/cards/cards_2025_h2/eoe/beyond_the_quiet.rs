// Generated from the card store by `just card header`: notes go below the end marker.
//! Beyond the Quiet {3}{W}{W}
//! Sorcery
//!
//! Exile all creatures and Spacecraft.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeyondTheQuiet
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::AnyOf(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Spacecraft),
    ]))))])
    .card();
