// Generated from the card store by `just card header`: notes go below the end marker.
//! Magistrate's Scepter {3}
//! Artifact
//!
//! {4}, {T}: Put a charge counter on this artifact.
//! {T}, Remove three charge counters from this artifact: Take an extra turn after this one.
// End of the generated card header.
// Provisional (unread 6ec79eeb1a32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagistratesScepter
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Charge, 3),
        ]))
        .effect(&extra_turn(you())),
    ])
    .card();
