// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Cruiser {3}{U}
//! Creature — Eldrazi Processor, 3/3
//!
//! Devoid (This card has no color.)
//! {2}{U}, Put a card an opponent owns from exile into that player's graveyard: Tap target
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticCruiser
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::process(1)]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
