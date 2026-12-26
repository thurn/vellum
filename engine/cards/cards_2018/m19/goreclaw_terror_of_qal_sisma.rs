// Generated from the card store by `just card header`: notes go below the end marker.
//! Goreclaw, Terror of Qal Sisma {3}{G}
//! Legendary Creature — Bear, 4/3
//!
//! Creature spells you cast with power 4 or greater cost {2} less to cast.
//! Whenever Goreclaw attacks, each creature you control with power 4 or greater gets +1/+1 and
//! gains trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoreclawTerrorOfQalSisma
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            SpellCost::Less(2),
        )),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(4),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
