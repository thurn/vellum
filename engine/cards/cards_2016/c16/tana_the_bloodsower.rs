// Generated from the card store by `just card header`: notes go below the end marker.
//! Tana, the Bloodsower {2}{R}{G}
//! Legendary Creature — Elf Druid, 2/2
//!
//! Trample
//! Whenever Tana deals combat damage to a player, create that many 1/1 green Saproling creature
//! tokens.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread a380049f441d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tana, the Bloodsower
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::TanaTheBloodsower
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &SAPROLING, Amount::Carried, Arrival::NONE),
        ),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&SAPROLING]);
