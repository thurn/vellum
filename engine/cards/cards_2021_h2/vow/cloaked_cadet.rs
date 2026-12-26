// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloaked Cadet {4}{G}
//! Creature — Human Ranger, 2/4
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! Whenever one or more +1/+1 counters are put on one or more Humans you control, draw a card. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HUMANS_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Human),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::CloakedCadet
    .abilities(&[
        Ability::TRAINING,
        Ability::triggered(
            &const {
                Trigger::counters_put_on_any(
                    Some(CounterKind::PlusOne),
                    vellum_card::Subject::A(HUMANS_YOU_CONTROL),
                )
            },
        )
        .effect(&draw(you(), 1))
        .triggers_once_each_turn(),
    ])
    .card();
