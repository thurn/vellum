// Generated from the card store by `just card header`: notes go below the end marker.
//! Duelcraft Trainer {3}{W}
//! Creature — Human Soldier, 3/3
//!
//! First strike
//! Coven — At the beginning of combat on your turn, if you control three or more creatures with
//! different powers, target creature you control gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 931195782f66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelcraftTrainer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
