// Generated from the card store by `just card header`: notes go below the end marker.
//! Shu Farmer {1}{W}
//! Creature — Human, 1/1
//!
//! {T}: You gain 1 life. Activate only during your turn, before attackers are declared.
// End of the generated card header.
// Provisional (unread f0012d7e3536, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuFarmer
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .effect(&gain_life(you(), 1))])
    .card();
