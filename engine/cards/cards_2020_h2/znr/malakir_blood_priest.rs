// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Blood-Priest {1}{B}
//! Creature — Vampire Cleric, 2/1
//!
//! When this creature enters, each opponent loses X life and you gain X life, where X is the number
//! of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior,
//! and Wizard.)
// End of the generated card header.
// Phase draft 3f15b433a129: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalakirBloodPriest
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Party(Players::You),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Party(Players::You),
            },
        ]))])
    .card();
