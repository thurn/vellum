// Generated from the card store by `just card header`: notes go below the end marker.
//! Erratic Cyclops {3}{R}
//! Creature — Cyclops Shaman, 0/8
//!
//! Trample
//! Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where
//! X is that spell's mana value.
// End of the generated card header.
// Phase draft 3baeb61a8b26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErraticCyclops
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(Objects::TriggeredOn),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
