// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Blood-Priest {1}{B}
//! Creature — Vampire Cleric, 2/1
//!
//! When this creature enters, each opponent loses X life and you gain X life, where X is the number
//! of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior,
//! and Wizard.)
// End of the generated card header.
// Provisional (unread 3f15b433a129, rulings, ui): `just set debt` says what is left to settle.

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
