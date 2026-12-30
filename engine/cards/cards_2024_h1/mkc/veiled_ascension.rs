// Generated from the card store by `just card header`: notes go below the end marker.
//! Veiled Ascension {3}{W}
//! Enchantment
//!
//! When this enchantment enters, put a flying counter on each face-down creature you control.
//! Face-down creatures you control enter with a flying counter on them.
//! At the beginning of your upkeep, you may cloak the top card of your library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE_DOWN: Filter = Filter::All(&[creature(), yours(), Filter::FaceDown]);

pub static CARD: CardDef = Printed::VeiledAscension
    .abilities(&[
        when_enters(&add_counters(permanents(FACE_DOWN), CounterKind::Flying, 1)),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &FACE_DOWN,
            CounterKind::Flying,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, you()))
            .effect(&may(you(), &Effect::cloak_top(&Players::You, 1))),
    ])
    .card();
