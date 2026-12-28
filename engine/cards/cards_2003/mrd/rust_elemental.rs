// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust Elemental {4}
//! Artifact Creature — Elemental, 4/4
//!
//! Flying
//! At the beginning of your upkeep, sacrifice another artifact. If you can't, tap this creature and
//! you lose 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RustElemental
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_another(you(), Filter::Types(Types::ARTIFACT)),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[Effect::Tap(this()), lose_life(you(), 4)]),
            ),
        ])),
    ])
    .card();
