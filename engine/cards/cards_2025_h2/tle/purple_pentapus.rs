// Generated from the card store by `just card header`: notes go below the end marker.
//! Purple Pentapus {B}
//! Creature — Octopus Starfish, 1/1
//!
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
//! {2}{B}, Tap an untapped creature you control: Return this card from your graveyard to the
//! battlefield tapped.
// End of the generated card header.
// Provisional (unread 132603ad1fc1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::PurplePentapus
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            )],
        ))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
