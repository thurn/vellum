// Generated from the card store by `just card header`: notes go below the end marker.
//! Pheres-Band Raiders {5}{G}
//! Creature — Centaur Warrior, 5/5
//!
//! Inspired — Whenever this creature becomes untapped, you may pay {2}{G}. If you do, create a 3/3
//! green Centaur enchantment creature token.
// End of the generated card header.
// Provisional (unread 3c4439db162c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pheres-Band Raiders
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::PheresBandRaiders
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{G}")),
            if_then(if_you_do(), &create_tokens(you(), &CENTAUR, 1)),
        ]))])
    .card()
    .creating(&[&CENTAUR]);
