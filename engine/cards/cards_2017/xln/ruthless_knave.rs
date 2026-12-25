// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Knave {2}{B}
//! Creature — Orc Pirate, 3/2
//!
//! {2}{B}, Sacrifice a creature: Create two Treasure tokens. (They're artifacts with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! Sacrifice three Treasures: Draw a card.
// End of the generated card header.
// Provisional (unread de15c994ad23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RuthlessKnave
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&create_tokens(you(), &TREASURE, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Treasure),
            3,
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
