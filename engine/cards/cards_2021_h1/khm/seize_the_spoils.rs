// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Spoils {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token:
//! Add one mana of any color.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SeizeTheSpoils
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .card()
    .creating(&[&TREASURE]);
