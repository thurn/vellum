// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum, Patient Plotter {1}{B}
//! Legendary Creature — Halfling Horror, 3/1
//!
//! When Gollum leaves the battlefield, the Ring tempts you.
//! {B}, Sacrifice a creature: Return this card from your graveyard to your hand. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft 81efd1a35592: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GollumPatientPlotter
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&ring_tempts(you())),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
