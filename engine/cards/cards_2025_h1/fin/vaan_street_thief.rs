// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaan, Street Thief {2}{R}
//! Legendary Creature — Human Scout, 2/2
//!
//! Whenever one or more Scouts, Pirates, and/or Rogues you control deal combat damage to a player,
//! exile the top card of that player's library. You may cast it. If you don't, create a Treasure
//! token.
//! Whenever you cast a spell you don't own, put a +1/+1 counter on each Scout, Pirate, and Rogue
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const YOUR_SCOUTS_PIRATES_AND_ROGUES: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Scout),
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Rogue),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::VaanStreetThief
    .abilities(&[
        Ability::triggered(&Trigger::combat_damage_batch(
            YOUR_SCOUTS_PIRATES_AND_ROGUES,
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&Players::ThatPlayer, 1)),
            Effect::MayCast {
                player: you(),
                card: those(),
                terms: &CastTerms::PLAIN,
                free_below: None,
                copy: false,
                any_number: false,
                face: CastFace::Up,
                within_x: false,
                instead: None,
            },
            if_then(
                Condition::Not(&Condition::Did),
                &create_tokens(you(), &TREASURE, 1),
            ),
        ])),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Not(&Filter::Owned(&Players::You)),
        ))
        .effect(&add_counters(
            permanents(YOUR_SCOUTS_PIRATES_AND_ROGUES),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
