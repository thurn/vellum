// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaws of Defeat {3}{B}
//! Enchantment
//!
//! Whenever a creature you control enters, target opponent loses life equal to the difference
//! between that creature's power and its toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JawsOfDefeat
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(creature_you_control()),
    ))
    .target(&TargetSpec::opponent())
    .effect(&Effect::LoseLife {
        player: target_player(),
        amount: Amount::AbsoluteDifference(
            &Amount::Power(Objects::TriggeredOn),
            &Amount::Toughness(Objects::TriggeredOn),
        ),
    })])
    .card();
