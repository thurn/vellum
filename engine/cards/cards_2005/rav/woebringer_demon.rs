// Generated from the card store by `just card header`: notes go below the end marker.
//! Woebringer Demon {3}{B}{B}
//! Creature — Demon, 4/4
//!
//! Flying
//! At the beginning of each player's upkeep, that player sacrifices a creature of their choice. If
//! the player can't, sacrifice this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoebringerDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                sacrifice_chosen(that_player(), creature(), 1),
                if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
            ]),
        ),
    ])
    .card();
