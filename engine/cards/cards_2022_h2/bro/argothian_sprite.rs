// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Sprite {1}{G}
//! Creature — Faerie, 2/2
//!
//! This creature can't be blocked by artifact creatures.
//! {7}: Put two +1/+1 counters on this creature.
// End of the generated card header.
// Phase draft e9e6f7e5ed1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgothianSprite
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
        )),
        Ability::activated(Cost::mana(mana("{7}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card();
