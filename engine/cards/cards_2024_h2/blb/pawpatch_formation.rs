// Generated from the card store by `just card header`: notes go below the end marker.
//! Pawpatch Formation {1}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with flying.
//! • Destroy target enchantment.
//! • Draw a card. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You
//! gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::PawpatchFormation
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::FLYING),
            ]))],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        ),
        Mode::new(
            &sequence(&[draw(you(), 1), create_tokens(you(), &FOOD, 1)]),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
