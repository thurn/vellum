// Generated from the card store by `just card header`: notes go below the end marker.
//! MACH-1, Swooping Scoundrel {1}{B}
//! Legendary Artifact Creature — Human Villain, 1/3
//!
//! Flying
//! When MACH-1 enters and whenever you gain life, surveil 1. This ability triggers only once each
//! turn. (To surveil 1, look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::YOU_GAIN_LIFE;
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::Mach1SwoopingScoundrel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&EVENT_TRIGGER_1)
        .triggers_once_each_turn()
        .effect(&surveil(you(), 1))])
    .card();
