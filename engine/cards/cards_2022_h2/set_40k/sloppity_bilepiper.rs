// Generated from the card store by `just card header`: notes go below the end marker.
//! Sloppity Bilepiper {3}{B}
//! Creature — Demon, 3/3
//!
//! Jolly Gutpipes — {2}, {T}, Sacrifice a creature: The next creature spell you cast this turn has
//! cascade. (When you next cast a creature spell, exile cards from the top of your library until
//! you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the
//! exiled cards on the bottom in a random order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SloppityBilepiper
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&Effect::Keyword(&KeywordEffect::NextSpell(
        NextSpellEffect::NextSpellCascade(Filter::Types(Types::CREATURE)),
    )))])
    .flavor_words(&[FlavorWord::new(0, "Jolly Gutpipes")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
