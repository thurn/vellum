// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of Many {2}{G}{G}
//! Creature — Elf Druid, 3/3
//!
//! When this creature enters, draw a card for each opponent who controls fewer creatures than you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

static OPPONENTS: Amount = Amount::PlayerCount(Players::EachOpponent);

/// The opponents who control as many creatures as you or more.
static AT_LEAST_AS_MANY: Amount =
    Amount::PlayersWithAtLeastMore(Players::EachOpponent, 0, &CREATURES);

/// "For each opponent who controls fewer creatures than you": every other opponent.
pub static CARD: CardDef = Printed::VoiceOfMany
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Difference(&OPPONENTS, &AT_LEAST_AS_MANY),
    })])
    .card();
