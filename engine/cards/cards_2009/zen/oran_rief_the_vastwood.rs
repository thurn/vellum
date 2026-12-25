// Generated from the card store by `just card header`: notes go below the end marker.
//! Oran-Rief, the Vastwood
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {T}: Put a +1/+1 counter on each green creature that entered this turn.
// End of the generated card header.
// Provisional (unread fe84f79fc2a8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OranRiefTheVastwood
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::TAP).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
                Filter::EnteredThisTurn,
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
