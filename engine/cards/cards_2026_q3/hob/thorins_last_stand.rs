// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorin's Last Stand {2}{W}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +2/+1 until end of turn.
//! • Destroy target artifact or enchantment. You gain 2 life.
// End of the generated card header.
// Phase draft 35db9908e5bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThorinsLastStand
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &sequence(&[destroy(target()), gain_life(you(), 2)]),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            )],
        ),
    ]))])
    .card();
