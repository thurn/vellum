// Generated from the card store by `just card header`: notes go below the end marker.
//! Professional Wrestler {3}{G}
//! Creature — Human Warrior Performer, 4/4
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Phase draft ad31a6ff69e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ProfessionalWrestler
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
    ])
    .card()
    .creating(&[&TREASURE]);
