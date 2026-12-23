// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamdew Entrancer {2}{G}{U}
//! Creature — Frog Wizard, 3/4
//!
//! Reach
//! When this creature enters, tap up to one target creature and put three stun counters on it. If
//! you control that creature, draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamdewEntrancer
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        Effect::Tap(target()),
        add_counters(target(), CounterKind::Stun, 3),
        if_then(Condition::Is(target(), yours()), &draw(you(), 2)),
    ]))
    .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))])
    .card();
