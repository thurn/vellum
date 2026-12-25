// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryogenic Stasis {1}{U}
//! Instant
//!
//! Tap target creature and put a stun counter on it. (If a permanent with a stun counter would
//! become untapped, remove one from it instead.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 1c3e13a30222, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryogenicStasis
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
            draw(you(), 1),
        ]))])
    .card();
