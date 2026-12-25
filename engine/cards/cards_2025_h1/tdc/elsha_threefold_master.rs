// Generated from the card store by `just card header`: notes go below the end marker.
//! Elsha, Threefold Master {U}{R}{W}
//! Legendary Creature — Djinn Monk, 1/1
//!
//! Trample
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever Elsha deals combat damage to a player, create that many 1/1 white Monk creature tokens
//! with prowess.
// End of the generated card header.
// Provisional (unread e13a4a03bee6, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elsha, Threefold Master
static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::ElshaThreefoldMaster
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &MONK, Amount::Carried, Arrival::NONE),
        ),
    ])
    .card()
    .creating(&[&MONK]);
