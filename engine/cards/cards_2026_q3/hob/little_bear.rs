// Generated from the card store by `just card header`: notes go below the end marker.
//! Little Bear {2}{G}
//! Creature — Bear, 3/2
//!
//! Flash
//! When this creature enters, untap another target creature you control. If that creature is a
//! Bear, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 5efc12b77e5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LittleBear
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            Effect::Untap(target()),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Bear),
                ),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();
