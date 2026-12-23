// Generated from the card store by `just card header`: notes go below the end marker.
//! Chocobo Racetrack {3}{G}{G}
//! Artifact
//!
//! Landfall — Whenever a land you control enters, create a 2/2 green Bird creature token with
//! "Whenever a land you control enters, this token gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[land(), yours()])),
);

static BIRD: CardDef = Token::BirdTokenG
    .abilities(
        &[Ability::triggered(&LAND_YOU_CONTROL_ENTERS).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

pub static CARD: CardDef = Printed::ChocoboRacetrack
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .effect(&create_tokens(you(), &BIRD, 1))])
    .card()
    .creating(&[&BIRD]);
