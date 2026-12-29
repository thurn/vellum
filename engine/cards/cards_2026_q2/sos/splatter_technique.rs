// Generated from the card store by `just card header`: notes go below the end marker.
//! Splatter Technique {1}{U}{U}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Draw four cards.
//! • Splatter Technique deals 4 damage to each creature and planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplatterTechnique
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&draw(you(), 4), &[]),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))),
                amount: Amount::Fixed(4),
            },
            &[],
        ),
    ]))])
    .card();
