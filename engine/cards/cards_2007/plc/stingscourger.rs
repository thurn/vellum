// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingscourger {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Echo {3}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, return target creature an opponent controls to its owner's hand.
// End of the generated card header.
// Phase draft 8b256c1c19a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stingscourger
    .abilities(&[
        Ability::echo(mana("{3}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
