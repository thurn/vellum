// Generated from the card store by `just card header`: notes go below the end marker.
//! Lake-town
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
//! {2}{W}{U}, {T}, Sacrifice this land: Put two +1/+1 counters on target Human you control.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft f6fcff84a6c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LakeTown
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{W}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
