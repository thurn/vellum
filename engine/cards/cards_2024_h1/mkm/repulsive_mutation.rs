// Generated from the card store by `just card header`: notes go below the end marker.
//! Repulsive Mutation {X}{G}{U}
//! Instant
//!
//! Put X +1/+1 counters on target creature you control. Then counter up to one target spell unless
//! its controller pays mana equal to the greatest power among creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Join;

const YOUR_CREATURES: Objects = permanents(creature_you_control());

const TARGETS: &[TargetSpec] = &[
    TargetSpec::permanent(creature_you_control()),
    TargetSpec::up_to_one(TargetKind::Spell, Filter::Any),
];

pub static CARD: CardDef = Printed::RepulsiveMutation
    .abilities(&[Ability::spell()
        .targeting(TARGETS)
        .joined(&[Join::StopThen])
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            unless(
                &counter(nth_target(1)),
                Players::ControllerOf(nth_target(1)),
                Cost::part(&CostPart::GenericFor(&Amount::Greatest(
                    Stat::Power,
                    &YOUR_CREATURES,
                ))),
            ),
        ]))])
    .card();
