// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Derision {2}{B}{B}
//! Instant
//!
//! Destroy target creature or planeswalker. Create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 7b6c822c5f59: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DeadlyDerision
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
