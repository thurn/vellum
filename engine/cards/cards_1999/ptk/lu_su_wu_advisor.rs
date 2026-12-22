// Generated from the card store by `just card header`: notes go below the end marker.
//! Lu Su, Wu Advisor {3}{U}{U}
//! Legendary Creature — Human Advisor, 1/2
//!
//! {T}: Draw a card. Activate only during your turn, before attackers are declared.
// End of the generated card header.
// Phase draft 220a27f9311c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuSuWuAdvisor
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .effect(&draw(you(), 1))])
    .card();
