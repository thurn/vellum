// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai's Summons {3}{U}{U}
//! Sorcery
//!
//! Create a 2/2 blue Djinn Monk creature token with flying.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread adae08fe3065, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ojutai's Summons
static DJINN_MONK: CardDef = Token::DjinnMonkToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::OjutaisSummons
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &DJINN_MONK, 1)),
        Ability::rebound(),
    ])
    .card()
    .creating(&[&DJINN_MONK]);
