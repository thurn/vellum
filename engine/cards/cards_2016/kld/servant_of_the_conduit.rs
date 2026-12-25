// Generated from the card store by `just card header`: notes go below the end marker.
//! Servant of the Conduit {1}{G}
//! Creature — Elf Druid, 2/2
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! {T}, Pay {E}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 727b9277269a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ServantOfTheConduit
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 1)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
