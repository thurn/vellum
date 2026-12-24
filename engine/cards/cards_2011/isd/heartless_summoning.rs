// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartless Summoning {1}{B}
//! Enchantment
//!
//! Creature spells you cast cost {2} less to cast.
//! Creatures you control get -1/-1.
// End of the generated card header.
// Provisional (unread 4806a73c1712, rulings, ui): `just set debt` says what is left to settle.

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
