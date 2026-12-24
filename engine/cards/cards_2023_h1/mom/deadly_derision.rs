// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Derision {2}{B}{B}
//! Instant
//!
//! Destroy target creature or planeswalker. Create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 7b6c822c5f59, rulings, ui): `just set debt` says what is left to settle.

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
