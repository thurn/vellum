// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonders' Enclave
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}: Draw a card. Activate only if you control a creature with power 4 or greater.
// End of the generated card header.
// Phase draft 8bedf4a95697: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondersEnclave
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
