// Generated from the card store by `just card header`: notes go below the end marker.
//! Send in the Pest {1}{B}
//! Sorcery
//!
//! Each opponent discards a card. You create a 1/1 black and green Pest creature token with
//! "Whenever this token attacks, you gain 1 life."
// End of the generated card header.
// Provisional (unread b71ae269ba28, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Send in the Pest
static PEST: CardDef = Token::PestToken
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::SendInThePest
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard(each_opponent(), 1),
        create_tokens(you(), &PEST, 1),
    ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&PEST]);
