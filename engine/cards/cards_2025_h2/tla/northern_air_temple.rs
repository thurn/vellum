// Generated from the card store by `just card header`: notes go below the end marker.
//! Northern Air Temple {B}
//! Legendary Enchantment — Shrine
//!
//! When Northern Air Temple enters, each opponent loses X life and you gain X life, where X is the
//! number of Shrines you control.
//! Whenever another Shrine you control enters, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SHRINE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Shrine),
    Filter::Whose(&Players::You),
]);
const SHRINES: Amount = Amount::Count(&permanents(SHRINE_YOU_CONTROL));
const ANOTHER_SHRINE_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::Another(SHRINE_YOU_CONTROL));

pub static CARD: CardDef = Printed::NorthernAirTemple
    .abilities(&[
        when_enters(&sequence(&[
            Effect::LoseLife {
                player: Players::EachOpponent,
                amount: SHRINES,
            },
            Effect::GainLife {
                player: Players::You,
                amount: SHRINES,
            },
        ])),
        Ability::triggered(&ANOTHER_SHRINE_ENTERS).effect(&sequence(&[
            lose_life(Players::EachOpponent, 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
