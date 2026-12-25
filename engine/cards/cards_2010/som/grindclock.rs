// Generated from the card store by `just card header`: notes go below the end marker.
//! Grindclock {2}
//! Artifact
//!
//! {T}: Put a charge counter on this artifact.
//! {T}: Target player mills X cards, where X is the number of charge counters on this artifact.
// End of the generated card header.
// Provisional (unread c1ea32f45c22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grindclock
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::TAP)
            .where_x()
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
    ])
    .card();
