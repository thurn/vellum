// Generated from the card store by `just card header`: notes go below the end marker.
//! Blur of Blades {1}{R}
//! Instant
//!
//! Put a -1/-1 counter on target creature. Blur of Blades deals 2 damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (unread f53e8ad07256, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlurOfBlades
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 1),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
