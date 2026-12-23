// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Lord Zuko {R}{W}{B}
//! Legendary Creature — Human Noble Ally, 2/4
//!
//! Firebending X, where X is Fire Lord Zuko's power. (Whenever this creature attacks, add X {R}.
//! This mana lasts until end of combat.)
//! Whenever you cast a spell from exile and whenever a permanent you control enters from exile, put
//! a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireLordZuko
    .abilities(&[
        Ability::firebending(&firebending_mana(Amount::Power(Objects::This))),
        Ability::triggered(
            &Trigger::casts_from(Players::You, Filter::Any, Zone::Exile).also(&Trigger::of(
                TriggerEvent::EntersFrom(Zone::Exile),
                vellum_card::Subject::A(Filter::Whose(&Players::You)),
            )),
        )
        .effect(&add_counters(
            Objects::All {
                zone: Zone::Battlefield,
                filter: creature_you_control(),
            },
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
