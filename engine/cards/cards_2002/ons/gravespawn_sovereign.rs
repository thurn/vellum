// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravespawn Sovereign {4}{B}{B}
//! Creature — Zombie, 3/3
//!
//! Tap five untapped Zombies you control: Put target creature card from a graveyard onto the
//! battlefield under your control.
// End of the generated card header.
// Phase draft e70e22376759: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GravespawnSovereign
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(5),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&put_onto_battlefield(&PutOnto {
        objects: target(),
        under: Some(you()),
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
    }))])
    .card();
