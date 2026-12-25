// Generated from the card store by `just card header`: notes go below the end marker.
//! Spotter Thopter {8}
//! Artifact Creature — Thopter, 4/5
//!
//! Prototype {3}{U} — 2/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Flying
//! When this creature enters, scry X, where X is its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] =
    &[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&Effect::Scry {
            player: you(),
            count: Amount::Power(Objects::This),
        })];
const FACE: Face = Printed::SpotterThopter
    .keywords(Keywords::FLYING)
    .abilities(ABILITIES)
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]);

pub static CARD: CardDef = card(Card::SpotterThopter, &[FACE, FACE.prototyped()]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
