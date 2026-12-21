// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartless Summoning {1}{B}
//! Enchantment
//!
//! Creature spells you cast cost {2} less to cast.
//! Creatures you control get -1/-1.
// End of the generated card header.
// Phase draft 4806a73c1712: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartlessSummoning
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::Less(2),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .card();
