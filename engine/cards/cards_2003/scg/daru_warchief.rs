// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Warchief {2}{W}{W}
//! Creature — Human Soldier, 1/1
//!
//! Soldier spells you cast cost {1} less to cast.
//! Soldier creatures you control get +1/+2.
// End of the generated card header.
// Phase draft 7c031691a7e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruWarchief
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Soldier),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Soldier),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
    ])
    .card();
