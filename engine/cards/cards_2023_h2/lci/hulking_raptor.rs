// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulking Raptor {2}{G}{G}
//! Creature — Dinosaur, 5/3
//!
//! Ward {2}
//! At the beginning of your first main phase, add {G}{G}.
// End of the generated card header.
// Phase draft 73562f8cbabe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkingRaptor
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .effect(&add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(2))),
    ])
    .card();
