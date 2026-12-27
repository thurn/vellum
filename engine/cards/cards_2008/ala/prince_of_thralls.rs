// Generated from the card store by `just card header`: notes go below the end marker.
//! Prince of Thralls {4}{U}{B}{B}{R}
//! Creature — Demon, 7/7
//!
//! Whenever a permanent an opponent controls is put into a graveyard, put that card onto the
//! battlefield under your control unless that opponent pays 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a permanent an opponent controls is put into a graveyard".
const OPPONENTS_PERMANENT_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::Whose(&Players::EachOpponent)),
);

/// "Put that card onto the battlefield under your control".
static TAKE_IT: PutOnto =
    onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You);

/// "That opponent", who controlled the permanent as it last existed on the battlefield.
const THAT_OPPONENT: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::PrinceOfThralls
    .abilities(&[
        Ability::triggered(&OPPONENTS_PERMANENT_DIES).effect(&unless(
            &put_onto_battlefield(&TAKE_IT),
            THAT_OPPONENT,
            Cost::of_parts(&[CostPart::Life(3)]),
        )),
    ])
    .card();
