// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman of the Pack {1}{B}{G}
//! Creature — Elf Shaman, 3/2
//!
//! When this creature enters, target opponent loses life equal to the number of Elves you control.
// End of the generated card header.
// Provisional (unread 3566fc00ec1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamanOfThePack
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
