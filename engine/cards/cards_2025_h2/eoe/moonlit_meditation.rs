// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlit Meditation {2}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature you control
//! The first time you would create one or more tokens each turn, you may instead create that many
//! tokens that are copies of enchanted permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlitMeditation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::Whose(&Players::You),
        ]))),
        Ability::replacing(
            &Replacement::tokens_created(
                Players::You,
                Rewrite::MayCreateCopiesOf(Objects::AttachedTo),
            )
            .first_each_turn(),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
