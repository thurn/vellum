// Generated from the card store by `just card header`: notes go below the end marker.
//! The Modern Age {1}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Draw a card, then discard a card.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Vector Glider
//! Enchantment Creature — Spirit, 2/3
//!
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TheModernAge,
    PrintedShape::TheModernAge,
    &[
        Printed::TheModernAge.abilities(&[
            Ability::chapters::<1, 2>().effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::VectorGlider.keywords(Keywords::FLYING),
    ],
);
