// Generated from the card store by `just card header`: notes go below the end marker.
//! You Hear Something on Watch {1}{W}
//! Instant
//!
//! Choose one —
//! • Rouse the Party — Creatures you control get +1/+1 until end of turn.
//! • Set Off Traps — This spell deals 5 damage to target attacking creature.
// End of the generated card header.
// Provisional (unread 640abab63f1f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouHearSomethingOnWatch
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Rouse the Party")),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )],
        )
        .costed(ManaCost::NONE, Some("Set Off Traps")),
    ]))])
    .card();
