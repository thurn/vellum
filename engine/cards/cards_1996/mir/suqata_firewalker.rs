// Generated from the card store by `just card header`: notes go below the end marker.
//! Suq'Ata Firewalker {1}{U}{U}
//! Creature — Human Wizard, 0/1
//!
//! This creature can't be the target of red spells or abilities from red sources.
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuqataFirewalker
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetedBySource(Objects::This, Filter::Colors(Colors::RED)),
            when: When::Never,
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
