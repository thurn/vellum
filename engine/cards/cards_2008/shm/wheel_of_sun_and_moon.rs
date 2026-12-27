// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel of Sun and Moon {G/W}{G/W}
//! Enchantment — Aura
//!
//! Enchant player
//! If a card would be put into enchanted player's graveyard from anywhere, instead that card is
//! revealed and put on the bottom of that player's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WheelOfSunAndMoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::replacing(&Replacement::put_on_bottom(
            &Filter::All(&[Filter::Owned(&Players::Enchanted), nontoken()]),
            Zone::Graveyard,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
