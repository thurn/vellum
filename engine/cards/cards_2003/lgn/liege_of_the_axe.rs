// Generated from the card store by `just card header`: notes go below the end marker.
//! Liege of the Axe {3}{W}
//! Creature — Human Soldier, 2/3
//!
//! Vigilance
//! Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, untap it.
// End of the generated card header.
// Provisional (unread 81e55af29144, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiegeOfTheAxe
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&Effect::Untap(this()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{W}")))])
    .card();
