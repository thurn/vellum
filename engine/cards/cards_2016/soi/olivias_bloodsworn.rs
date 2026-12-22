// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia's Bloodsworn {1}{B}
//! Creature — Vampire Soldier, 2/1
//!
//! Flying
//! This creature can't block.
//! {R}: Target Vampire gains haste until end of turn.
// End of the generated card header.
// Phase draft 919d02c60540: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OliviasBloodsworn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vampire),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
