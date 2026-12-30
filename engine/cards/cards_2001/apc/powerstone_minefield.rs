// Generated from the card store by `just card header`: notes go below the end marker.
//! Powerstone Minefield {2}{R}{W}
//! Enchantment
//!
//! Whenever a creature attacks or blocks, this enchantment deals 2 damage to it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static A_CREATURE_ATTACKS: Trigger = Trigger::of(TriggerEvent::Attacks, Subject::A(creature()));

static A_CREATURE_BLOCKS: Trigger =
    Trigger::of(TriggerEvent::Blocks { what: None }, Subject::A(creature()));

static TWO_DAMAGE: Effect = Effect::DealDamage {
    to: Recipients::Permanents(Objects::TriggeredOn),
    amount: Amount::Fixed(2),
};

pub static CARD: CardDef = Printed::PowerstoneMinefield
    .abilities(&[
        Ability::triggered(&A_CREATURE_ATTACKS).effect(&TWO_DAMAGE),
        Ability::triggered(&A_CREATURE_BLOCKS)
            .effect(&TWO_DAMAGE)
            .in_paragraph_before(),
    ])
    .card();
