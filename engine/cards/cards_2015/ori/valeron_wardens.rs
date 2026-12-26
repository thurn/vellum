// Generated from the card store by `just card header`: notes go below the end marker.
//! Valeron Wardens {2}{G}
//! Creature — Human Monk, 1/3
//!
//! Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two
//! +1/+1 counters on it and it becomes renowned.)
//! Whenever a creature you control becomes renowned, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::ValeronWardens
    .abilities(&[
        Ability::renown(2),
        Ability::triggered(&Trigger::of(
            TriggerEvent::BecomesRenowned,
            Subject::A(creature_you_control()),
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
