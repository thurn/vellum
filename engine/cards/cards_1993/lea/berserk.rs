// Generated from the card store by `just card header`: notes go below the end marker.
//! Berserk {G}
//! Instant
//!
//! Cast this spell only before the combat damage step.
//! Target creature gains trample and gets +X/+0 until end of turn, where X is its power. At the
//! beginning of the next end step, destroy that creature if it attacked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Berserk
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::BeforeStep(TurnStep::CombatDamage),
    })
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::AddKeywords(Keywords::TRAMPLE),
                        Modification::pt_by(
                            &Amount::Power(Objects::Target(SpecIx::new(0))),
                            &Amount::Fixed(0),
                            PtSigns::Plus,
                        ),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::Is(carried_object(), Filter::AttackedThisTurn),
                &destroy(carried_object()),
            ),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
