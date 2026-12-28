// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrumming Stone {5}
//! Legendary Artifact
//!
//! Spells you cast have ripple 4. (Whenever you cast a spell, you may reveal the top four cards of
//! your library. You may cast spells with the same name as that spell from among the revealed cards
//! without paying their mana costs. Put the rest on the bottom of your library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells you cast".
const YOUR_SPELLS: Filter = Filter::All(&[yours(), Filter::InZone(Zone::Stack)]);

pub static CARD: CardDef = Printed::ThrummingStone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(YOUR_SPELLS),
        condition: None,
        modifications: &[Modification::grant_to_cards(0)],
    })])
    .grants(&[Ability::ripple(4)])
    .card();
