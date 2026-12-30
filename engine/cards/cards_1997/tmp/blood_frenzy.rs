// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Frenzy {1}{R}
//! Instant
//!
//! Cast this spell only before the combat damage step.
//! Target attacking or blocking creature gets +4/+0 until end of turn. Destroy that creature at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodFrenzy
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::InPhaseBefore(TurnStep::FirstStrikeDamage),
    })
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(4, 0)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
