// Generated from the card store by `just card header`: notes go below the end marker.
//! Setzer, Wandering Gambler {1}{B}{R}
//! Legendary Creature — Human Rogue Pilot, 2/2
//!
//! When Setzer enters, create The Blackjack, a legendary 3/3 colorless Vehicle artifact token with
//! flying and crew 2.
//! Whenever a Vehicle you control deals combat damage to a player, flip a coin.
//! Whenever you win a coin flip, create two tapped Treasure tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

static THE_BLACKJACK: CardDef = Token::TheBlackjack
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::crew(2)])
    .card();

pub static CARD: CardDef =
    Printed::SetzerWanderingGambler
        .abilities(&[
            when_enters(&create_tokens(you(), &THE_BLACKJACK, 1)),
            Ability::triggered(&Trigger::deals_damage(
                Subject::A(Filter::All(&[
                    Filter::Subtype(Subtype::Vehicle),
                    Filter::Whose(&Players::You),
                ])),
                Dealing::Combat,
                DealtTo::Player,
            ))
            .effect(&flip_coin(you())),
            Ability::triggered(&Trigger::wins_coin_flip(Players::You)).effect(
                &create_tokens_arriving(you(), &TREASURE, Amount::Fixed(2), Arrival::TAPPED),
            ),
        ])
        .card()
        .creating(&[&THE_BLACKJACK, &TREASURE]);
