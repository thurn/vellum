// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedship Impact {1}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. If its mana value was 2 or less, create a Lander token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land
//! card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::SeedshipImpact
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(2),
                ),
                &create_tokens(you(), &LANDER, 1),
            ),
        ]))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
