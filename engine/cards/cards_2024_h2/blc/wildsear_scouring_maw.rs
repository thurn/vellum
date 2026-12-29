// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildsear, Scouring Maw {3}{R}{G}
//! Legendary Creature — Elemental Wolf, 6/6
//!
//! Trample
//! Enchantment spells you cast from your hand have cascade. (Whenever you cast an enchantment spell
//! from your hand, exile cards from the top of your library until you exile a nonland card that
//! costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in
//! a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Enchantment spells you cast from your hand". A card you cast from another player's hand is not
/// one: you control the spell, but its owner is that player.
const ENCHANTMENTS_FROM_YOUR_HAND: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Owned(&Players::You),
    yours(),
    Filter::CastFromOwnersHand,
    Filter::InZone(Zone::Stack),
]);

pub static CARD: CardDef = Printed::WildsearScouringMaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(ENCHANTMENTS_FROM_YOUR_HAND),
        condition: None,
        modifications: &[Modification::grant_to_cards(0)],
    })])
    .grants(&[Ability::cascade()])
    .card();
