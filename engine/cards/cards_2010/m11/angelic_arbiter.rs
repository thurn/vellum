// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Arbiter {5}{W}{W}
//! Creature — Angel, 5/6
//!
//! Flying
//! Each opponent who cast a spell this turn can't attack with creatures.
//! Each opponent who attacked with a creature this turn can't cast spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::TurnDeed;

pub static CARD: CardDef = Printed::AngelicArbiter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::OpponentsWho(TurnDeed::CastASpell),
            what: Governed::Attack(permanents(creature())),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::OpponentsWho(TurnDeed::AttackedWithACreature),
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
