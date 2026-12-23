// Generated from the card store by `just card header`: notes go below the end marker.
//! Karakyk Guardian {3}{G}{U}{R}
//! Creature — Dragon, 6/5
//!
//! Flying, vigilance, trample
//! This creature has hexproof as long as it hasn't dealt damage yet. (It can't be the target of
//! spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarakykGuardian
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
