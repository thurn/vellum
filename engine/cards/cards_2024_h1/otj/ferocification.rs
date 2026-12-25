// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocification {2}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, choose one —
//! • Target creature you control gets +2/+0 until end of turn.
//! • Target creature you control gains menace and haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ferocification
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(2, 0)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::AddKeywords(
                            Keywords::MENACE.union(Keywords::HASTE),
                        )],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
            ]),
        ),
    ])
    .card();
