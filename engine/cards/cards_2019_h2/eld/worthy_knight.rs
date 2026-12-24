// Generated from the card store by `just card header`: notes go below the end marker.
//! Worthy Knight {1}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever you cast a Knight spell, create a 1/1 white Human creature token.
// End of the generated card header.
// Provisional (unread cc33fbb591da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Worthy Knight
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::WorthyKnight
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Knight),
    ))
    .effect(&create_tokens(you(), &HUMAN, 1))])
    .card()
    .creating(&[&HUMAN]);
