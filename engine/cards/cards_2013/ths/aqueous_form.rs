// Generated from the card store by `just card header`: notes go below the end marker.
//! Aqueous Form {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked.
//! Whenever enchanted creature attacks, scry 1. (Look at the top card of your library. You may put
//! that card on the bottom.)
// End of the generated card header.
// Provisional (unread c64ca5306c00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AqueousForm
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&scry(you(), 1)),
    ])
    .card();
