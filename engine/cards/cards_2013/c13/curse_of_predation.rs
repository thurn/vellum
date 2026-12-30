// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Predation {2}{G}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a creature attacks enchanted player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::CurseOfPredation
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, Subject::A(creature()))
                    .attacking(Players::Enchanted)
            },
        )
        .effect(&add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1)),
    ])
    .card();
