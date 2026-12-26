// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Lumberknot {2}{B}{G}
//! Creature — Treefolk, 1/4
//!
//! Each creature you control with toughness greater than its power assigns combat damage equal to
//! its toughness rather than its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientLumberknot
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Stat {
                    stat: Stat::Toughness,
                    cmp: Comparison::MoreThan,
                    value: StatValue::OwnPower,
                },
            ]),
        },
        Assigns::Toughness,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
