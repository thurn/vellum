// Generated from the card store by `just card header`: notes go below the end marker.
//! Incriminate {1}{B}
//! Sorcery
//!
//! Choose two target creatures controlled by the same player. That player sacrifices one of them of
//! their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&target(), &nth_target(1));

pub static CARD: CardDef = Printed::Incriminate
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature().controlled_by_target(0),
        ])
        .effect(&sacrifice_chosen(
            Players::ControllerOf(BOTH),
            Filter::OneOf(&BOTH),
            1,
        ))])
    .card();
