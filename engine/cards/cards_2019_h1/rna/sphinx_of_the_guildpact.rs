// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of the Guildpact {7}
//! Artifact Creature — Sphinx, 5/5
//!
//! Sphinx of the Guildpact is all colors.
//! Flying
//! Hexproof from monocolored (This creature can't be the target of monocolored spells or abilities
//! your opponents control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfTheGuildpact
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF_FROM_MONOCOLORED))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetColors(Colors::ALL)],
    })])
    .card();
