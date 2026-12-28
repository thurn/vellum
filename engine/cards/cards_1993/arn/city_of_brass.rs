// Generated from the card store by `just card header`: notes go below the end marker.
//! City of Brass
//! Land
//!
//! Whenever this land becomes tapped, it deals 1 damage to you.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CityOfBrass
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&deal_damage_to(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
