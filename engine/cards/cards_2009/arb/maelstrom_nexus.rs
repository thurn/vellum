// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Nexus {W}{U}{B}{R}{G}
//! Enchantment
//!
//! The first spell you cast each turn has cascade. (When you cast your first spell, exile cards
//! from the top of your library until you exile a nonland card that costs less. You may cast it
//! without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The first spell you cast each turn".
const FIRST_SPELL: Filter = Filter::All(&[
    nth_cast_by_its_caster(1),
    yours(),
    Filter::InZone(Zone::Stack),
]);

pub static CARD: CardDef = Printed::MaelstromNexus
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(FIRST_SPELL),
        condition: None,
        modifications: &[Modification::grant_to_cards(0)],
    })])
    .grants(&[Ability::cascade()])
    .card();
