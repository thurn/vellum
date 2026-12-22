// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Hive {6}{G}{G}
//! Creature — Elemental Insect, 6/6
//!
//! Trample
//! Whenever this creature deals combat damage to a player, create that many 1/1 green Insect
//! creature tokens.
// End of the generated card header.
// Phase draft daab90f5a9a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Living Hive
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::LivingHive
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &INSECT, Amount::Carried, Arrival::NONE),
        ),
    ])
    .card()
    .creating(&[&INSECT]);
