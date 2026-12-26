// Generated from the card store by `just card header`: notes go below the end marker.
//! Heron of Hope {3}{W}
//! Creature — Bird, 2/3
//!
//! Flying
//! If you would gain life, you gain that much life plus 1 instead.
//! {1}{W}: This creature gains lifelink until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeronOfHope
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
