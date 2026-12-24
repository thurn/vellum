// Generated from the card store by `just card header`: notes go below the end marker.
//! Lofty Denial {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}. If you control a creature with flying,
//! counter that spell unless its controller pays {4} instead.
// End of the generated card header.
// Provisional (unread 98a0592a9f2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoftyDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &unless_its_controller_pays(&counter(target()), mana("{4}")),
            &unless_its_controller_pays(&counter(target()), mana("{1}")),
        ))])
    .card();
