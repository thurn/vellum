// Generated from the card store by `just card header`: notes go below the end marker.
//! Rural Recruit {3}{G}
//! Creature — Human Peasant, 1/1
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! When this creature enters, create a 3/1 green Boar creature token.
// End of the generated card header.
// Provisional (unread 5c5e1e6818f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rural Recruit
static BOAR: CardDef = Token::BoarToken.card();

pub static CARD: CardDef = Printed::RuralRecruit
    .abilities(&[
        Ability::TRAINING,
        when_enters(&create_tokens(you(), &BOAR, 1)),
    ])
    .card()
    .creating(&[&BOAR]);
