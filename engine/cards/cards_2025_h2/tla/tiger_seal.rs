// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiger-Seal {U}
//! Creature — Cat Seal, 3/3
//!
//! Vigilance
//! At the beginning of your upkeep, tap this creature.
//! Whenever you draw your second card each turn, untap this creature.
// End of the generated card header.
// Phase draft a6ddf9a07407: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigerSeal
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&Effect::Tap(this())),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .effect(&Effect::Untap(this())),
    ])
    .card();
