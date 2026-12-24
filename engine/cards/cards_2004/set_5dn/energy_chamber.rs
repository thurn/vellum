// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Chamber {2}
//! Artifact
//!
//! At the beginning of your upkeep, choose one —
//! • Put a +1/+1 counter on target artifact creature.
//! • Put a charge counter on target noncreature artifact.
// End of the generated card header.
// Provisional (unread 35b98f4722b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnergyChamber
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(
                    &add_counters(target(), CounterKind::PlusOne, 1),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::CREATURE),
                        ]),
                    )],
                ),
                Mode::new(
                    &add_counters(target(), CounterKind::Charge, 1),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Not(&Filter::Types(Types::CREATURE)),
                        ]),
                    )],
                ),
            ]),
        ),
    ])
    .card();
