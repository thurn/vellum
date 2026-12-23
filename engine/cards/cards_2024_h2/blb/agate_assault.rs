// Generated from the card store by `just card header`: notes go below the end marker.
//! Agate Assault {2}{R}
//! Sorcery
//!
//! Choose one —
//! • Agate Assault deals 4 damage to target creature. If that creature would die this turn, exile
//! it instead.
//! • Exile target artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgateAssault
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
