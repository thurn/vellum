// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Emeria {2}{W}
//! Creature — Archon, 2/3
//!
//! Flying
//! Each player can't cast more than one spell each turn.
//! Nonbasic lands your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread 352645dbd39e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfEmeria
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]))),
    ])
    .card();
