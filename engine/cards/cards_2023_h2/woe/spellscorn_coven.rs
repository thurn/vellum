// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellscorn Coven {3}{B}
//! Creature — Faerie Warlock, 2/3
//!
//! Flying
//! When this creature enters, each opponent discards a card.
//!
//! Take It Back {2}{U}
//! Instant — Adventure
//!
//! Return target spell to its owner's hand. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (unread db43edf2ccec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SpellscornCoven,
    PrintedShape::SpellscornCoven,
    &[
        Printed::SpellscornCoven
            .keywords(Keywords::FLYING)
            .abilities(&[when_enters(&discard(each_opponent(), 1))]),
        Printed::TakeItBack.abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&return_to_hand(target()))]),
    ],
);
