// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonscale Boon {3}{G}
//! Instant
//!
//! Put two +1/+1 counters on target creature and untap it.
// End of the generated card header.
// Phase draft cd2f60e787b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonscaleBoon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            Effect::Untap(target()),
        ]))])
    .card();
