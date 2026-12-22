// Generated from the card store by `just card header`: notes go below the end marker.
//! Briarknit Kami {3}{G}{G}
//! Creature — Spirit, 3/3
//!
//! Whenever you cast a Spirit or Arcane spell, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 43469c14a3ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BriarknitKami
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
