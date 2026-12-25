// Generated from the card store by `just card header`: notes go below the end marker.
//! Bestial Fury {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card at the beginning of the next turn's upkeep.
//! Whenever enchanted creature becomes blocked, it gets +4/+0 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread ce7230e663da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BestialFury
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&delay(3)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesBlocked { by: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&modify(
            that_card(),
            &[
                Modification::ModifyPt(4, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
