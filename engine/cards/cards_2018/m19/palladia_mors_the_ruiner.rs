// Generated from the card store by `just card header`: notes go below the end marker.
//! Palladia-Mors, the Ruiner {3}{R}{G}{W}
//! Legendary Creature — Elder Dragon, 6/6
//!
//! Flying, vigilance, trample
//! Palladia-Mors has hexproof as long as it hasn't dealt damage yet.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalladiaMorsTheRuiner
    .keywords(
        Keywords::FLYING
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Not(&Condition::Is(
            Objects::This,
            Filter::HasDealtDamage,
        ))),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card();
