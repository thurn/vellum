// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Advisor {3}{B}
//! Creature — Human Advisor, 1/1
//!
//! {T}: Target opponent discards a card. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Provisional (unread 45d3815ee78f, rulings, ui): `just set debt` says what is left to settle.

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
