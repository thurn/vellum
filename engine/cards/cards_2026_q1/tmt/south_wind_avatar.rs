// Generated from the card store by `just card header`: notes go below the end marker.
//! South Wind Avatar {3}{B}
//! Creature — Snake Spirit Avatar, 3/4
//!
//! Deathtouch
//! Whenever another creature you control dies, you gain life equal to its toughness.
//! Whenever you gain life, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread e8182f77cef8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SouthWindAvatar
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
