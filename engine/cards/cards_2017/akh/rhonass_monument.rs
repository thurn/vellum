// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhonas's Monument {3}
//! Legendary Artifact
//!
//! Green creature spells you cast cost {1} less to cast.
//! Whenever you cast a creature spell, target creature you control gets +2/+2 and gains trample
//! until end of turn.
// End of the generated card header.
// Phase draft ec982b28e646: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhonassMonument
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
