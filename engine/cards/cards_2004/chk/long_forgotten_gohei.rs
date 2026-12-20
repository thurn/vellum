// Generated from the card store by `just card header`: notes go below the end marker.
//! Long-Forgotten Gohei {3}
//! Artifact
//!
//! Arcane spells you cast cost {1} less to cast.
//! Spirit creatures you control get +1/+1.
// End of the generated card header.
// Phase draft ec68f9e0ca10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongForgottenGohei
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Arcane),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spirit),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
