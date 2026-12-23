// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the Grove {2}{G}
//! Creature — Hydra, 2/2
//!
//! At the beginning of your end step, put a +1/+1 counter on this creature.
//! Whenever another nontoken creature you control enters, it endures X, where X is the number of
//! counters on this creature. (Put X +1/+1 counters on the creature that entered or create an X/X
//! white Spirit creature token.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

static ANOTHER_NONTOKEN_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WardenOfTheGrove
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&ANOTHER_NONTOKEN_CREATURE_ENTERS).effect(&Effect::Keyword(&endure(
            Objects::TriggeredOn,
            Amount::AllCounters(&Objects::This),
        ))),
    ])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
