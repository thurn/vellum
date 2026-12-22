// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorating Boon {1}{G}
//! Enchantment
//!
//! Whenever a player cycles a card, you may put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft eab5fed3339b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvigoratingBoon
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::creature())
    .effect(&may(
        you(),
        &add_counters(target(), CounterKind::PlusOne, 1),
    ))])
    .card();
