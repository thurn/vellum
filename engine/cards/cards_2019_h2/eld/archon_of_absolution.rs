// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Absolution {3}{W}
//! Creature — Archon, 3/2
//!
//! Flying
//! Protection from white (This creature can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything white.)
//! Creatures can't attack you or planeswalkers you control unless their controller pays {1} for
//! each of those creatures.
// End of the generated card header.
// Provisional (unread 99ad3ce8322e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfAbsolution
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCostWithPlaneswalkers(ManaCost::generic(1)),
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
