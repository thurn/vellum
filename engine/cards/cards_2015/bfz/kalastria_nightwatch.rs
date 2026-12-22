// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalastria Nightwatch {4}{B}
//! Creature — Vampire Warrior Ally, 4/5
//!
//! Whenever you gain life, this creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 38bf6f6a0ae8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KalastriaNightwatch
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
