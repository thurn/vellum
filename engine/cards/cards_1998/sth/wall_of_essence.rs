// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Essence {1}{W}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! Whenever this creature is dealt combat damage, you gain that much life.
// End of the generated card header.
// Phase draft ce8e7f9e1388: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfEssence
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::This, true)).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
        ),
    ])
    .card();
