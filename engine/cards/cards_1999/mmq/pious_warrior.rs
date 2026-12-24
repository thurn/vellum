// Generated from the card store by `just card header`: notes go below the end marker.
//! Pious Warrior {3}{W}
//! Creature — Human Rebel Warrior, 2/3
//!
//! Whenever this creature is dealt combat damage, you gain that much life.
// End of the generated card header.
// Provisional (unread 68d7d674117b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiousWarrior
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::This, true)).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
        ),
    ])
    .card();
