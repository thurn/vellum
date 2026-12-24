// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Aberration {3}{U}{B}
//! Creature — Horror, */*
//!
//! Consuming Aberration's power and toughness are each equal to the number of cards in your
//! opponents' graveyards.
//! Whenever you cast a spell, each opponent reveals cards from the top of their library until they
//! reveal a land card, then puts those cards into their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENTS_CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachOpponent,
    Filter::Any,
));

pub static CARD: CardDef = Printed::ConsumingAberration
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&OPPONENTS_CARDS, &OPPONENTS_CARDS)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&for_each_player(
            each_opponent(),
            &sequence(&[
                reveal_until(that_player(), land()),
                put_into_graveyard(those()),
            ]),
        )),
    ])
    .card();
