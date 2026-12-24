// Generated from the card store by `just card header`: notes go below the end marker.
//! M'Ress, Crew Coordinator {4}{W}
//! Legendary Creature — Caitian Officer, 4/4
//!
//! Landfall — Whenever a land you control enters, create two 1/1 red Officer creature tokens.
// End of the generated card header.
// Phase draft db8e5ae5a46e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: M'Ress, Crew Coordinator
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::MressCrewCoordinator
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&create_tokens(you(), &OFFICER, 2))])
    .card()
    .creating(&[&OFFICER]);
