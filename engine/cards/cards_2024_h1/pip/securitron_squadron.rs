// Generated from the card store by `just card header`: notes go below the end marker.
//! Securitron Squadron {1}{W}
//! Artifact Creature — Robot, 2/2
//!
//! Squad {3} (As an additional cost to cast this spell, you may pay {3} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Vigilance
//! Whenever a creature token you control enters, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread b429afd2204e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::SecuritronSquadron
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::SQUAD,
        Ability::triggered(&TRIGGER_0).effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
    ])
    .casting(&[CastingOption::squad(mana("{3}"))])
    .card();
