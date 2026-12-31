// Generated from the card store by `just card header`: notes go below the end marker.
//! Livonya Silone {2}{R}{R}{G}{G}
//! Legendary Creature — Human Warrior, 4/4
//!
//! First strike; legendary landwalk (This creature can't be blocked as long as defending player
//! controls a legendary land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

pub static CARD: CardDef = Printed::LivonyaSilone
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::DefendingPlayerControls(&LEGENDARY_LAND),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
