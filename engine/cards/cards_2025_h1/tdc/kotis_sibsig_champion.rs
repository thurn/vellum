// Generated from the card store by `just card header`: notes go below the end marker.
//! Kotis, Sibsig Champion {B}{G}{U}
//! Legendary Creature — Zombie Warrior, 3/3
//!
//! Once during each of your turns, you may cast a creature spell from your graveyard by exiling
//! three other cards from your graveyard in addition to paying its other costs.
//! Whenever one or more creatures you control enter, if one or more of them entered from a
//! graveyard or was cast from a graveyard, put two +1/+1 counters on Kotis.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::KotisSibsigChampion
    .abilities(&[
        Ability::cast_from_graveyard_each_turn_paying(&EachTurnCast {
            spells: creature(),
            parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
            exiled_instead: false,
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard),
                Subject::A(creature_you_control()),
            )
            .batched(),
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
