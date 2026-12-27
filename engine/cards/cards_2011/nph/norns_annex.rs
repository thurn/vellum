// Generated from the card store by `just card header`: notes go below the end marker.
//! Norn's Annex {3}{W/P}{W/P}
//! Artifact
//!
//! ({W/P} can be paid with either {W} or 2 life.)
//! Creatures can't attack you or planeswalkers you control unless their controller pays {W/P} for
//! each of those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NornsAnnex
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackCostWithPlaneswalkers(mana("{W/P}")),
        when: When::AsUsual,
    })])
    .card();
