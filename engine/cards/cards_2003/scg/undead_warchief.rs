// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Warchief {2}{B}{B}
//! Creature — Zombie, 1/1
//!
//! Zombie spells you cast cost {1} less to cast.
//! Zombie creatures you control get +2/+1.
// End of the generated card header.
// Phase draft 79883569e1c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndeadWarchief
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Zombie),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .card();
