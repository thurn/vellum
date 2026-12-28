// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhet-Tomb Mystic {1}{U}
//! Creature — Zombie Bird Wizard, 2/1
//!
//! Flying
//! Each creature card in your hand has cycling {1}{U}. ({1}{U}, Discard that card: Draw a card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature card in your hand".
const YOUR_CREATURE_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    yours(),
    Filter::InZone(Zone::Hand),
]);

pub static CARD: CardDef = Printed::RhetTombMystic
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(YOUR_CREATURE_CARDS),
        condition: None,
        modifications: &[Modification::grant_to_cards(0)],
    })])
    .grants(&[Ability::cycling(mana("{1}{U}"))])
    .card();
