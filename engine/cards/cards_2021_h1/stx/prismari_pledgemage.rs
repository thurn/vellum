// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari Pledgemage {U/R}{U/R}
//! Creature — Orc Wizard, 3/3
//!
//! Defender
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can attack this
//! turn as though it didn't have defender.
// End of the generated card header.
// Provisional (unread 35c234b1ccf8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismariPledgemage
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&Effect::ChangeRule {
        rule: &attack_despite_defender(Objects::This),
        duration: Duration::EndOfTurn,
    })])
    .card();
