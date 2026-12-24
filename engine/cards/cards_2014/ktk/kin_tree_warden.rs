// Generated from the card store by `just card header`: notes go below the end marker.
//! Kin-Tree Warden {G}
//! Creature — Human Warrior, 1/1
//!
//! {2}: Regenerate this creature.
//! Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 7b3f66b852d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinTreeWarden
    .abilities(&[Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{G}")))])
    .card();
