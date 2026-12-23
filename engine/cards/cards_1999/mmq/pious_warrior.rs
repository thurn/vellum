// Generated from the card store by `just card header`: notes go below the end marker.
//! Pious Warrior {3}{W}
//! Creature — Human Rebel Warrior, 2/3
//!
//! Whenever this creature is dealt combat damage, you gain that much life.
// End of the generated card header.
// Phase draft 68d7d674117b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
