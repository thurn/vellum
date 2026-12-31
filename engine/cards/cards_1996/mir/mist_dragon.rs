// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist Dragon {4}{U}{U}
//! Creature — Dragon, 4/4
//!
//! {0}: This creature gains flying. (This effect lasts indefinitely.)
//! {0}: This creature loses flying. (This effect lasts indefinitely.)
//! {3}{U}{U}: This creature phases out. (While it's phased out, it's treated as though it doesn't
//! exist. It phases in before you untap during your next untap step.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistDragon
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&phase_out(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
