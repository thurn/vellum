// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent Yearling {1}{R}
//! Creature — Dinosaur, 3/2
//!
//! Trample
//! Whenever another Dinosaur you control enters, you may have this creature's base power become
//! equal to that creature's power until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BelligerentYearling
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::Another(Filter::All(&[Filter::Subtype(Subtype::Dinosaur), yours()])),
    ))
    .effect(&may(
        you(),
        &modify(
            this(),
            &[Modification::SetBasePower(&Amount::Power(
                Objects::TriggeredOn,
            ))],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
