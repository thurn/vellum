// Generated from the card store by `just card header`: notes go below the end marker.
//! Don & Leo, Problem Solvers {3}{W/U}{W/U}
//! Legendary Creature — Mutant Ninja Turtle, 4/6
//!
//! Vigilance
//! At the beginning of your end step, exile up to one target artifact you control and up to one
//! target creature you control. Then return them to the battlefield under their owners' control.
// End of the generated card header.
// Provisional (unread 455fbf8003dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonLeoProblemSolvers
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&sequence(&[
                exile(Objects::And(&target(), &nth_target(1))),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
