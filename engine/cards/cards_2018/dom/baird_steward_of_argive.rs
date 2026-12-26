// Generated from the card store by `just card header`: notes go below the end marker.
//! Baird, Steward of Argive {2}{W}{W}
//! Legendary Creature — Human Soldier, 2/4
//!
//! Vigilance
//! Creatures can't attack you or planeswalkers you control unless their controller pays {1} for
//! each of those creatures.
// End of the generated card header.
// Provisional (unread 7e8bf63e14b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BairdStewardOfArgive
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackCostWithPlaneswalkers(ManaCost::generic(1)),
        when: When::AsUsual,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
