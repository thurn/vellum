// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirate Ship {4}{U}
//! Creature — Human Pirate, 4/3
//!
//! This creature can't attack unless defending player controls an Island.
//! {T}: This creature deals 1 damage to any target.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 93fd987f7417, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PirateShip
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();
