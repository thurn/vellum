// Generated from the card store by `just card header`: notes go below the end marker.
//! Nefarious Imp {2}{B}
//! Creature — Imp, 2/1
//!
//! Flying
//! Whenever one or more permanents you control leave the battlefield, scry 1. (Look at the top card
//! of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::NefariousImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::of(TriggerEvent::Leaves, Subject::A(Filter::Any))
            .whose(Players::You)
            .batched(),
    )
    .effect(&scry(you(), 1))])
    .card();
