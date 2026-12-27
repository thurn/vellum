// Generated from the card store by `just card header`: notes go below the end marker.
//! Otherworld Atlas {4}
//! Artifact — Book
//!
//! {T}: Put a charge counter on this artifact.
//! {T}: Each player draws a card for each charge counter on this artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtherworldAtlas
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::TAP).effect(&Effect::Draw {
            player: each_player(),
            count: Amount::Counters(Objects::This, CounterKind::Charge),
        }),
    ])
    .card();
