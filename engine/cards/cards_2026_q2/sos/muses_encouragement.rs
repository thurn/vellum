// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse's Encouragement {4}{U}
//! Instant
//!
//! Create a 3/3 blue and red Elemental creature token with flying.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 1723f643c034, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Muse's Encouragement
static ELEMENTAL: CardDef = Token::ElementalTokenUr33.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MusesEncouragement
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &ELEMENTAL, 1),
        surveil(you(), 2),
    ]))])
    .card()
    .creating(&[&ELEMENTAL]);
