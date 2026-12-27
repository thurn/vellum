// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's Caress {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. If that creature was a Human, you gain life equal to its toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DeathsCaress
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Subtype(Subtype::Human)),
            &sequence(&[
                destroy(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(Objects::Target(SpecIx::new(0))),
                },
            ]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
