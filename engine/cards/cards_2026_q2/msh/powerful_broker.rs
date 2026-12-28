// Generated from the card store by `just card header`: notes go below the end marker.
//! Powerful Broker {2}{G}
//! Creature — Human Villain, 3/3
//!
//! {T}: For each kind of counter on target permanent or player, give that permanent or player
//! another counter of that kind. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PowerfulBroker
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .as_a_sorcery()
        .target(&TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any))
        .effect(&add_each_counter_kind(Recipients::target(SpecIx::new(0))))])
    .card();
