// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Deceit {1}{U}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! {3}: Turn this creature face down.
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfDeceit
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}"))).effect(&turn_face_down(this()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
