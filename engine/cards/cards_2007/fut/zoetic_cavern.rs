// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoetic Cavern
//! Land
//!
//! {T}: Add {C}.
//! Morph {2} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft df597fca8162: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZoeticCavern
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}")))])
    .card();
