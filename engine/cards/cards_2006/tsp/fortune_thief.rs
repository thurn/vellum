// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortune Thief {4}{R}
//! Creature — Human Rogue, 0/1
//!
//! Damage that would reduce your life total to less than 1 reduces it to 1 instead.
//! Morph {R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortuneThief
    .abilities(&[Ability::replacing(&Replacement::damage_life_floor(1))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{R}{R}")))])
    .card();
