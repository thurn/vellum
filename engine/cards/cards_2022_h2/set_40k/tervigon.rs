// Generated from the card store by `just card header`: notes go below the end marker.
//! Tervigon {X}{1}{G}
//! Creature — Tyranid, 0/0
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Trample
//! Spawn Termagants — Whenever this creature deals combat damage to a player, create that many 1/1
//! green Tyranid creature tokens.
// End of the generated card header.
// Provisional (unread e4e9977711ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tervigon
static TYRANID: CardDef = Token::TyranidTokenG11.card();

pub static CARD: CardDef = Printed::Tervigon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &TYRANID, Amount::Carried, Arrival::NONE),
        ),
    ])
    .flavor_words(&[FlavorWord::new(2, "Spawn Termagants")])
    .card()
    .creating(&[&TYRANID]);
