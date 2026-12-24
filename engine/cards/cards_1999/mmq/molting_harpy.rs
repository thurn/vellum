// Generated from the card store by `just card header`: notes go below the end marker.
//! Molting Harpy {B}
//! Creature — Harpy Mercenary, 2/1
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {2}.
// End of the generated card header.
// Phase draft 104556292cf2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MoltingHarpy
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{2}"))),
        ])
        .card();
