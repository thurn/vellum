// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonstone Eulogist {3}{B}{B}
//! Creature — Bat Warlock, 4/4
//!
//! Flying
//! Whenever a creature an opponent controls dies, you create a Blood token. (It's an artifact with
//! "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and you gain 1 life.
// End of the generated card header.
// Provisional (unread de50010a9afc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::MoonstoneEulogist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &BLOOD, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).says_you(),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&BLOOD]);
