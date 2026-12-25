// Generated from the card store by `just card header`: notes go below the end marker.
//! Towashi Guide-Bot {4}
//! Artifact Creature — Construct, 2/1
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! {4}, {T}: Draw a card. This ability costs {1} less to activate for each modified creature you
//! control. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (unread b30cb1b805db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowashiGuideBot
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ]))))
            .effect(&draw(you(), 1)),
    ])
    .card();
