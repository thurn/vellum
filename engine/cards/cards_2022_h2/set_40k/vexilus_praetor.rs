// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexilus Praetor {3}{W}
//! Creature — Custodes Warrior, 3/4
//!
//! Flash
//! Vigilance
//! Aegis of the Emperor — Commanders you control have protection from everything.
// End of the generated card header.
// Provisional (unread 7baac6c6f56d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexilusPraetor
    .keywords(Keywords::FLASH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Commander,
        ])),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::EVERYTHING)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Aegis of the Emperor")])
    .card();
