// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattered Ratter {1}{R}
//! Creature — Human Peasant, 2/2
//!
//! Whenever a Rat you control becomes blocked, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TatteredRatter
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::BecomesBlocked { by: None },
        Subject::A(Filter::All(&[Filter::Subtype(Subtype::Rat), yours()])),
    ))
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
