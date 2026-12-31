// Generated from the card store by `just card header`: notes go below the end marker.
//! Awesome Presence {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked unless defending player pays {3} for each creature they
//! control that's blocking it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwesomePresence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockCostAgainst {
                blockers: permanents(creature()),
                attackers: &Filter::OneOf(&Objects::AttachedTo),
                cost: &CostPart::GenericFor(&Amount::Fixed(3)),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
