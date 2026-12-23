// Generated from the card store by `just card header`: notes go below the end marker.
//! Wartime Protestors {3}{R}
//! Creature — Human Rebel Ally, 4/4
//!
//! Haste
//! Whenever another Ally you control enters, put a +1/+1 counter on that creature and it gains
//! haste until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_ALLY_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WartimeProtestors
    .keywords(Keywords::HASTE)
    .abilities(
        &[Ability::triggered(&ANOTHER_ALLY_ENTERS).effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))],
    )
    .card();
