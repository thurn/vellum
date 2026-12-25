// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermal Blast {4}{R}
//! Instant
//!
//! Thermal Blast deals 3 damage to target creature.
//! Threshold — Thermal Blast deals 5 damage instead if there are seven or more cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 6f2858c2ee5f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThermalBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .card();
