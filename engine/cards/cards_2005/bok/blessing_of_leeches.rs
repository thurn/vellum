// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessing of Leeches {2}{B}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! At the beginning of your upkeep, you lose 1 life.
//! {0}: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread 29de2737a426, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessingOfLeeches
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 1)),
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
