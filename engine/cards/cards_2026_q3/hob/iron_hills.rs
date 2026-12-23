// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Hills
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
//! {2}{R}{W}, {T}, Sacrifice this land: Put two +1/+1 counters on target Dwarf you control.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft f8ed3d3ebf29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronHills
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{R}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Dwarf),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
