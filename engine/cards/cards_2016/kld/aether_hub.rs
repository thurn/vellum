// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Hub
//! Land
//!
//! When this land enters, you get {E} (an energy counter).
//! {T}: Add {C}.
//! {T}, Pay {E}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 31a9f77619fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherHub
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 1)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
