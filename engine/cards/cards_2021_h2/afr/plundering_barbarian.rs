// Generated from the card store by `just card header`: notes go below the end marker.
//! Plundering Barbarian {2}{R}
//! Creature — Dwarf Barbarian, 2/2
//!
//! When this creature enters, choose one —
//! • Smash the Chest — Destroy target artifact.
//! • Pry It Open — Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add
//! one mana of any color.")
// End of the generated card header.
// Provisional (unread 21219521bb9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PlunderingBarbarian
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            )
            .costed(ManaCost::NONE, Some("Smash the Chest")),
            Mode::new(&create_tokens(you(), &TREASURE, 1), &[])
                .costed(ManaCost::NONE, Some("Pry It Open")),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
