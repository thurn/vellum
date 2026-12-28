// Generated from the card store by `just card header`: notes go below the end marker.
//! Cantankerous Captain {2}{R}
//! Creature — Tellarite Officer, 2/3
//!
//! At the beginning of combat on your turn, target creature you control gets +1/+0 until end of
//! turn. Then that creature gains menace until end of turn if creatures you control have total
//! power 8 or greater. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CantankerousCaptain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Compare(
                        Amount::Power(permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(8),
                    ),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::MENACE)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
