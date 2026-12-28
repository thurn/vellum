// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghalta the Immovable {8}{W}
//! Legendary Creature — Elder Dinosaur, 0/7
//!
//! This spell costs {X} less to cast, where X is the greatest toughness among creatures you
//! control.
//! Creatures you control can attack as though they didn't have defender.
//! Each creature you control with toughness greater than its power assigns combat damage equal to
//! its toughness rather than its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhaltaTheImmovable
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Greatest(
                Stat::Toughness,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::rule_change(&attack_despite_defender(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        })),
        Ability::rule_change(&assigns_combat_damage(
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
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
