// Generated from the card store by `just card header`: notes go below the end marker.
//! Hesitation {1}{U}
//! Enchantment
//!
//! When a player casts a spell, sacrifice this enchantment and counter that spell.
// End of the generated card header.
// Provisional (unread ba6008421f91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hesitation
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                sacrifice(this()),
                counter(Objects::TriggeredOn),
            ])),
    ])
    .card();
