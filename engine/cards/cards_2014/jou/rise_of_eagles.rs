// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of Eagles {4}{U}{U}
//! Sorcery
//!
//! Create two 2/2 blue Bird enchantment creature tokens with flying. Scry 1. (Look at the top card
//! of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 85e66841c1bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rise of Eagles
static BIRD: CardDef = Token::BirdTokenU22.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RiseOfEagles
    .abilities(&[
        Ability::spell().effect(&sequence(&[create_tokens(you(), &BIRD, 2), scry(you(), 1)]))
    ])
    .card()
    .creating(&[&BIRD]);
