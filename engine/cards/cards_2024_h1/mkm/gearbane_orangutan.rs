// Generated from the card store by `just card header`: notes go below the end marker.
//! Gearbane Orangutan {2}{R}
//! Creature — Ape, 2/2
//!
//! Reach
//! When this creature enters, choose one —
//! • Destroy up to one target artifact.
//! • Sacrifice an artifact. If you do, put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &destroy(target()),
        &[TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        )],
    ),
    Mode::new(
        &sequence(&[
            sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 2)),
        ]),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::GearbaneOrangutan
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();
