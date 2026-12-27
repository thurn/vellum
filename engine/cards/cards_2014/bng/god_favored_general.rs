// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Favored General {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two
//! 1/1 white Soldier enchantment creature tokens.
// End of the generated card header.
// Provisional (unread 90e8475e6b62, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: God-Favored General
static SOLDIER: CardDef = Token::SoldierTokenW11EnchantmentCreatureSoldier.card();

pub static CARD: CardDef = Printed::GodFavoredGeneral
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{W}")),
            if_then(if_you_do(), &create_tokens(you(), &SOLDIER, 2)),
        ]))])
    .card()
    .creating(&[&SOLDIER]);
