// Generated from the card store by `just card header`: notes go below the end marker.
//! Data, Exploring Humanity {4}{U}
//! Legendary Artifact Creature — Android Scientist, 4/4
//!
//! Seek out — Whenever you draw your second card each turn, discover 4. (Exile cards from the top
//! of your library until you exile a nonland card with mana value 4 or less. Cast it without paying
//! its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::DataExploringHumanity
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&DISCOVER),
    ])
    .card();
