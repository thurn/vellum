// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigil for the Lost {3}{W}
//! Enchantment
//!
//! Whenever a creature you control dies, you may pay {X}. If you do, you gain X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
pub static CARD: CardDef = Printed::VigilForTheLost
    .abilities(&[Ability::triggered(
        &const { Trigger::of(TriggerEvent::Dies, Subject::A(creature_you_control())) },
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{X}")),
        if_then(
            if_you_do(),
            &Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ),
    ]))])
    .card();
