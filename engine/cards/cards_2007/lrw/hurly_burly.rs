// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurly-Burly {1}{R}
//! Sorcery
//!
//! Choose one —
//! • Hurly-Burly deals 1 damage to each creature without flying.
//! • Hurly-Burly deals 1 damage to each creature with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurlyBurly
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                amount: Amount::Fixed(1),
            },
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                amount: Amount::Fixed(1),
            },
            &[],
        ),
    ]))])
    .card();
