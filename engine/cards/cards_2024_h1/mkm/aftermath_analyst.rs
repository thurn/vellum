// Generated from the card store by `just card header`: notes go below the end marker.
//! Aftermath Analyst {1}{G}
//! Creature — Elf Detective, 1/3
//!
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! {3}{G}, Sacrifice this creature: Return all land cards from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AftermathAnalyst
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::SACRIFICE])).effect(
            &put_onto_battlefield(&PutOnto {
                objects: cards_in(Zone::Graveyard, &Players::You, land()),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .card();
