// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightdrinker Moroii {3}{B}
//! Creature — Vampire, 4/2
//!
//! Flying
//! When this creature enters, you lose 3 life.
//! Disguise {B}{B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightdrinkerMoroii
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .wordings(&[Wording::of(0).says_you()])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{B}{B}")))])
    .card();
