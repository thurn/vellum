// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Sieve {U}{B}
//! Artifact
//!
//! {T}, Sacrifice five artifacts: Take an extra turn after this one.
// End of the generated card header.
// Provisional (unread b6860c0e127d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeSieve
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 5),
    ]))
    .effect(&extra_turn(you()))])
    .card();
