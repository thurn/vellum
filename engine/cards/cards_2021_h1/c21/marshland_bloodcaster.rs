// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshland Bloodcaster {4}{B}
//! Creature — Vampire Warlock, 3/5
//!
//! Flying
//! {1}{B}, {T}: Rather than pay the mana cost of the next spell you cast this turn, you may pay
//! life equal to that spell's mana value.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshlandBloodcaster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellLifeCost),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
