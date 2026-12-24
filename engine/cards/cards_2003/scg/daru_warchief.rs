// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Warchief {2}{W}{W}
//! Creature — Human Soldier, 1/1
//!
//! Soldier spells you cast cost {1} less to cast.
//! Soldier creatures you control get +1/+2.
// End of the generated card header.
// Provisional (unread 7c031691a7e2, rulings, ui): `just set debt` says what is left to settle.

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
