// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Circle {2}{W}{W}
//! Enchantment
//!
//! {1}: Any player may pay {1}. If no one does, the next time a source of your choice would deal
//! damage to you this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticCircle
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&unless_any(
            &prevent_next_damage_from_chosen_source(Players::You, &Filter::Any),
            Players::EachPlayer,
            Cost::mana(mana("{1}")),
        )),
    ])
    .wordings(&[Wording::of(0).says_offer_first()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
