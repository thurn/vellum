// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Cover {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked except by creatures with flying or reach.
//! Enchanted creature can't be the target of spells or abilities your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyCover
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::OnlyMatching(&Filter::AnyOf(&[
                Filter::Keywords(Keywords::FLYING),
                Filter::Keywords(Keywords::REACH),
            ])),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedByOpponents(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
