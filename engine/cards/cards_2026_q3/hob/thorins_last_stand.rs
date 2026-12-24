// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorin's Last Stand {2}{W}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +2/+1 until end of turn.
//! • Destroy target artifact or enchantment. You gain 2 life.
// End of the generated card header.
// Provisional (unread 35db9908e5bd, rulings, ui): `just set debt` says what is left to settle.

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
