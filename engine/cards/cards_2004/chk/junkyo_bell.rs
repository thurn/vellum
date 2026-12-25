// Generated from the card store by `just card header`: notes go below the end marker.
//! Junkyo Bell {4}
//! Artifact
//!
//! At the beginning of your upkeep, you may have target creature you control get +X/+X until end of
//! turn, where X is the number of creatures you control. If you do, sacrifice that creature at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread 4ef28711c326, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JunkyoBell
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &modify(
                        target(),
                        &[Modification::plus_pt_by(
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]))),
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]))),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
                if_then(Condition::Did, &delay_with(1, target())),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
