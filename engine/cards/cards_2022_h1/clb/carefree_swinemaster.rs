// Generated from the card store by `just card header`: notes go below the end marker.
//! Carefree Swinemaster {2}{G}
//! Creature — Gnome Ranger, 1/4
//!
//! Whenever this creature attacks, you may pay {1}{G}. If you do, create a 2/2 green Boar creature
//! token that's tapped and attacking.
// End of the generated card header.
// Provisional (unread 47b6fe2383c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Carefree Swinemaster
static BOAR: CardDef = Token::BoarToken.card();

pub static CARD: CardDef = Printed::CarefreeSwinemaster
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay(you(), mana("{1}{G}")),
        if_then(
            if_you_do(),
            &create_attacking_tokens(you(), &BOAR, 1, each_opponent()),
        ),
    ]))])
    .card()
    .creating(&[&BOAR]);
