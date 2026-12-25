// Generated from the card store by `just card header`: notes go below the end marker.
//! Clarion Spirit {1}{W}
//! Creature — Spirit, 2/2
//!
//! Whenever you cast your second spell each turn, create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (unread da3a528d47d9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Clarion Spirit
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ClarionSpirit
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
