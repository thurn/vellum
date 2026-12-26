// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathartic Pyre {1}{R}
//! Instant
//!
//! Choose one —
//! • Cathartic Pyre deals 3 damage to target creature or planeswalker.
//! • Discard up to two cards, then draw that many cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharticPyre
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )],
        ),
        Mode::new(
            &sequence(&[
                discard_up_to(you(), 2),
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ]),
            &[],
        ),
    ]))])
    .card();
