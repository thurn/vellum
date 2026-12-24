// Generated from the card store by `just card header`: notes go below the end marker.
//! Pretending Poxbearers {1}{W/B}
//! Creature — Human Citizen Ally, 2/1
//!
//! When this creature dies, create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (unread 613d29ffea73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pretending Poxbearers
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::PretendingPoxbearers
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ALLY, 1))])
    .card()
    .creating(&[&ALLY]);
