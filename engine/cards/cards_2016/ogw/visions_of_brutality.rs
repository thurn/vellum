// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Brutality {1}{B}
//! Enchantment — Aura
//!
//! Devoid (This card has no color.)
//! Enchant creature
//! Enchanted creature can't block.
//! Whenever enchanted creature deals damage, its controller loses that much life.
// End of the generated card header.
// Provisional (unread dba482d14ebf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VisionsOfBrutality
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Anything,
        ))
        .effect(&Effect::LoseLife {
            player: controller_of(that_card()),
            amount: Amount::Carried,
        }),
    ])
    .card();
