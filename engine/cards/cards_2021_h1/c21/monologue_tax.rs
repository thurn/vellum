// Generated from the card store by `just card header`: notes go below the end marker.
//! Monologue Tax {2}{W}
//! Enchantment
//!
//! Whenever an opponent casts their second spell each turn, you create a Treasure token.
// End of the generated card header.
// Provisional (unread 5aa97579802a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MonologueTax
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&create_tokens(you(), &TREASURE, 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&TREASURE]);
