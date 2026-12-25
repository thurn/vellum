// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazoret's Favor {2}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, you may have target creature you control get +2/+0 and
//! gain haste until end of turn. If you do, sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread cf4035d1bb51, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazoretsFavor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &modify(
                        target(),
                        &[
                            Modification::ModifyPt(2, 0),
                            Modification::AddKeywords(Keywords::HASTE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
                if_then(Condition::Did, &delay_with(1, target())),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
