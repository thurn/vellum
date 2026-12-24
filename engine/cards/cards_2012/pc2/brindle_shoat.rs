// Generated from the card store by `just card header`: notes go below the end marker.
//! Brindle Shoat {1}{G}
//! Creature — Boar, 1/1
//!
//! When this creature dies, create a 3/3 green Boar creature token.
// End of the generated card header.
// Provisional (unread 6055e3e206b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Brindle Shoat
static BOAR: CardDef = Token::BoarToken.card();

pub static CARD: CardDef = Printed::BrindleShoat
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &BOAR, 1))])
    .card()
    .creating(&[&BOAR]);
