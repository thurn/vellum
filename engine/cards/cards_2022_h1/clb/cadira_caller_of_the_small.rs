// Generated from the card store by `just card header`: notes go below the end marker.
//! Cadira, Caller of the Small {1}{G}{W}
//! Legendary Creature — Orc Ranger, 3/3
//!
//! Trample
//! Whenever Cadira deals combat damage to a player, for each token you control, create a 1/1 white
//! Rabbit creature token.
// End of the generated card header.
// Provisional (unread 76b964332478, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cadira, Caller of the Small
static RABBIT: CardDef = Token::RabbitToken.card();

pub static CARD: CardDef = Printed::CadiraCallerOfTheSmall
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(
                you(),
                &RABBIT,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ]))),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&RABBIT]);
