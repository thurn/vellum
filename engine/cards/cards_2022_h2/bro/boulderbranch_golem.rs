// Generated from the card store by `just card header`: notes go below the end marker.
//! Boulderbranch Golem {7}
//! Artifact Creature — Golem, 6/5
//!
//! Prototype {3}{G} — 3/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! When this creature enters, you gain life equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[when_enters(&Effect::GainLife {
    player: you(),
    amount: Amount::Power(Objects::This),
})];
const FACE: Face = Printed::BoulderbranchGolem
    .abilities(ABILITIES)
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]);

pub static CARD: CardDef = card(Card::BoulderbranchGolem, &[FACE, FACE.prototyped()]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
