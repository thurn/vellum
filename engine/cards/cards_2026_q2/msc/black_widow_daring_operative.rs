// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Widow, Daring Operative {4}{B}
//! Legendary Creature — Human Spy Hero, 3/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When Black Widow enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! Whenever Black Widow deals combat damage to a player, each opponent loses life equal to the
//! number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread f31214ce293f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackWidowDaringOperative
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .recipient_first()
            .effect(&Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            }),
    ])
    .card();
