// Generated from the card store by `just card header`: notes go below the end marker.
//! The Haunt of Hightower {4}{B}{B}
//! Legendary Creature — Vampire, 3/3
//!
//! Flying, lifelink
//! Whenever The Haunt of Hightower attacks, defending player discards a card.
//! Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on The
//! Haunt of Hightower.
// End of the generated card header.
// Provisional (unread 608133894b76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheHauntOfHightower
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        whenever_attacks(&discard(defending_player(), 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Any),
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
