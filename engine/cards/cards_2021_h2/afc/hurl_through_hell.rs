// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurl Through Hell {2}{B}{R}
//! Instant
//!
//! Exile target creature. Until the end of your next turn, you may cast that card and you may spend
//! mana as though it were mana of any color to cast that spell.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurlThroughHell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.any_color(),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
