// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Brood {2}{G}
//! Creature — Alien Insect, 1/1
//!
//! This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
//! Whenever one or more creature cards are put into your graveyard from anywhere, put that many
//! +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousBrood
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&cards_in(Zone::Graveyard, &you(), creature())),
        )),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::PutIntoGraveyard { from: None },
                vellum_card::Subject::A(creature()),
            )
            .whose(Players::You)
            .batched(),
        )
        .effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();
