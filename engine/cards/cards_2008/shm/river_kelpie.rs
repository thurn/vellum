// Generated from the card store by `just card header`: notes go below the end marker.
//! River Kelpie {3}{U}{U}
//! Creature — Beast, 3/3
//!
//! Whenever this creature or another permanent enters from a graveyard, draw a card.
//! Whenever a player casts a spell from a graveyard, draw a card.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverKelpie
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
                    vellum_card::Subject::ThisOr(Filter::Any),
                )
            },
        )
        .effect(&draw(you(), 1)),
        Ability::triggered(
            &const { Trigger::casts_from(Players::EachPlayer, Filter::Any, Zone::Graveyard) },
        )
        .effect(&draw(you(), 1)),
        Ability::persist(),
    ])
    .card();
