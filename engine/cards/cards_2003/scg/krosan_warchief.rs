// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Warchief {2}{G}
//! Creature — Beast, 2/2
//!
//! Beast spells you cast cost {1} less to cast.
//! {1}{G}: Regenerate target Beast.
// End of the generated card header.
// Phase draft 2c9c45e59298: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanWarchief
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Beast),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Beast),
            ))
            .effect(&regenerate(target())),
    ])
    .card();
