// Generated from the card store by `just card header`: notes go below the end marker.
//! Urban Retreat
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}, {W}, or {U}.
//! {2}, Return a tapped creature you control to its owner's hand: Put this card from your hand onto
//! the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrbanRetreat
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::return_to_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Tapped,
                Filter::Whose(&Players::You),
            ]))],
        ))
        .in_hand()
        .as_a_sorcery()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
