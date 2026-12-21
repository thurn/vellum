// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Advisor {3}{B}
//! Creature — Human Advisor, 1/1
//!
//! {T}: Target opponent discards a card. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Phase draft 45d3815ee78f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningAdvisor
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
