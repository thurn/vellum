// Generated from the card store by `just card header`: notes go below the end marker.
//! Five-Alarm Fire {1}{R}{R}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage, put a blaze counter on this enchantment.
//! Remove five blaze counters from this enchantment: It deals 5 damage to any target.
// End of the generated card header.
// Provisional (unread 13129d0122da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::FiveAlarmFire
    .abilities(&[
        Ability::triggered(&Trigger::deals_in_all(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
        ))
        .effect(&add_counters(this(), CounterKind::Blaze, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Blaze, 5)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5)),
    ])
    .card();
