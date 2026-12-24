// Generated from the card store by `just card header`: notes go below the end marker.
//! Capricious Sorcerer {2}{U}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! {T}: This creature deals 1 damage to any target. Activate only during your turn, before
//! attackers are declared.
// End of the generated card header.
// Provisional (unread 8908054428db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapriciousSorcerer
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
