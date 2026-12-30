// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Artisans {R}
//! Creature — Goblin Artificer, 1/1
//!
//! {T}: Flip a coin. If you win the flip, draw a card. If you lose the flip, counter target
//! artifact spell you control that isn't the target of an ability from another creature named
//! Goblin Artisans.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinArtisans
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::TargetedByAbilityOf(&Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Named("Goblin Artisans"),
                    Filter::Not(&Filter::OneOf(&Objects::This)),
                ]))),
            ]),
        ))
        .effect(&sequence(&[
            flip_coin(you()),
            if_else(if_you_win_the_flip(), &draw(you(), 1), &counter(target())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
