// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Apostle {3}{R}
//! Creature — Astartes Warlock, 3/3
//!
//! Gift of Chaos — {3}, {T}: The next noncreature spell you cast this turn has cascade. (When you
//! cast that spell, exile cards from the top of your library until you exile a nonland card that
//! costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in
//! a random order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkApostle
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellCascade(noncreature())),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Gift of Chaos")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
