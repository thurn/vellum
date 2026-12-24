// Generated from the card store by `just card header`: notes go below the end marker.
//! Gray and Adira, Forever Joined {2}{U/R}{U/R}
//! Legendary Creature — Trill Human Officer, 2/3
//!
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a
//! token that's a copy of target creature you control, except it isn't legendary. It gains haste
//! until end of turn. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 48451cbc16c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrayAndAdiraForeverJoined
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
