// Generated from the card store by `just card header`: notes go below the end marker.
//! Flourishing Hunter {4}{G}{G}
//! Creature — Wolf Spirit, 6/6
//!
//! When this creature enters, you gain life equal to the greatest toughness among other creatures
//! you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlourishingHunter
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Greatest(
            Stat::Toughness,
            &Objects::Other(&permanents(creature_you_control())),
        ),
    })])
    .card();
