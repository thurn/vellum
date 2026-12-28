// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Final Mercy {B}{B}
//! Sorcery
//!
//! Choose one —
//! • You lose 2 life. Destroy target creature or planeswalker.
//! • You lose 2 life. Empower Jace 6. (Put six loyalty counters on a Jace token you control. If you
//! don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]:
//! Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VraskasFinalMercy
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[lose_life(you(), 2), destroy(target())]),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )],
        ),
        Mode::new(
            &sequence(&[lose_life(you(), 2), empower_jace(Amount::Fixed(6))]),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
