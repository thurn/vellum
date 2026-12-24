// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstoppable Ogre {2}{R}
//! Artifact Creature — Ogre Warrior, 4/1
//!
//! When this creature enters, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 939c68d0a08a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstoppableOgre
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
