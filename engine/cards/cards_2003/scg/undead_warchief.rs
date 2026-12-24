// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Warchief {2}{B}{B}
//! Creature — Zombie, 1/1
//!
//! Zombie spells you cast cost {1} less to cast.
//! Zombie creatures you control get +2/+1.
// End of the generated card header.
// Provisional (unread 79883569e1c9, rulings, ui): `just set debt` says what is left to settle.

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
