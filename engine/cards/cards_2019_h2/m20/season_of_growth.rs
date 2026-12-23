// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of Growth {1}{G}
//! Enchantment
//!
//! Whenever a creature you control enters, scry 1. (Look at the top card of your library. You may
//! put that card on the bottom.)
//! Whenever you cast a spell that targets a creature you control, draw a card.
// End of the generated card header.
// Phase draft 5ad6c1c02ef7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SeasonOfGrowth
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                only: false,
            },
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
