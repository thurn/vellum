// Generated from the card store by `just card header`: notes go below the end marker.
//! Suplex {1}{R}
//! Sorcery
//!
//! Choose one —
//! • Suplex deals 3 damage to target creature. If that creature would die this turn, exile it
//! instead.
//! • Exile target artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Suplex
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                exile_instead_if_dies_this_turn(target()),
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        ),
    ]))])
    .card();
