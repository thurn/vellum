// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Baloths {4}{G}{G}
//! Creature — Beast, 6/6
//!
//! Trample
//! Landfall — Whenever a land you control enters, create a 4/4 green Beast creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::RampagingBaloths
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&create_tokens(you(), &BEAST, 1))])
    .card()
    .creating(&[&BEAST]);
