// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood's End {1}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Brotherhood's End deals 3 damage to each creature and each planeswalker.
//! • Destroy all artifacts with mana value 3 or less.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrotherhoodsEnd
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))),
                amount: Amount::Fixed(3),
            },
            &[],
        ),
        Mode::new(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                mana_value_at_most(3),
            ]))),
            &[],
        ),
    ]))])
    .card();
