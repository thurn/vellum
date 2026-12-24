// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorating Boon {1}{G}
//! Enchantment
//!
//! Whenever a player cycles a card, you may put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread eab5fed3339b, rulings, ui): `just set debt` says what is left to settle.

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
