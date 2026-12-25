// Generated from the card store by `just card header`: notes go below the end marker.
//! Smash to Dust {1}{R}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target creature with defender.
//! • Smash to Dust deals 1 damage to each creature your opponents control.
// End of the generated card header.
// Provisional (unread 08fe50866c98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmashToDust
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::DEFENDER),
                ]),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::Fixed(1),
            },
            &[],
        ),
    ]))])
    .card();
