// Generated from the card store by `just card header`: notes go below the end marker.
//! Bygone Bishop {2}{W}
//! Creature — Spirit Cleric, 2/3
//!
//! Flying
//! Whenever you cast a creature spell with mana value 3 or less, investigate. (Create a Clue token.
//! It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 8b7738efba24, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]) },
);

pub static CARD: CardDef = Printed::BygoneBishop
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
