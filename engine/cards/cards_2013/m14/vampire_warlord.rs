// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Warlord {4}{B}
//! Creature — Vampire Warrior, 4/2
//!
//! Sacrifice another creature: Regenerate this creature. (The next time this creature would be
//! destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft d715c48a1bef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireWarlord
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&regenerate(this())),
    ])
    .card();
