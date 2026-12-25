// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinshot Sniper {3}{R}
//! Artifact Creature — Goblin Archer, 2/3
//!
//! Reach
//! When this creature enters, it deals 2 damage to any target.
//! Channel — {1}{R}, Discard this card: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread b387f5747b24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinshotSniper
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::channel(mana("{1}{R}"))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
