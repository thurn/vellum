// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonscale Boon {3}{G}
//! Instant
//!
//! Put two +1/+1 counters on target creature and untap it.
// End of the generated card header.
// Provisional (unread cd2f60e787b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonscaleBoon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            Effect::Untap(target()),
        ]))])
    .card();
