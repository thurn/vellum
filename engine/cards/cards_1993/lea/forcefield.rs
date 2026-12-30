// Generated from the card store by `just card header`: notes go below the end marker.
//! Forcefield {3}
//! Artifact
//!
//! {1}: The next time an unblocked creature of your choice would deal combat damage to you this
//! turn, prevent all but 1 of that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNBLOCKED_CREATURE: &Filter =
    &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]);

pub static CARD: CardDef = Printed::Forcefield
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&prevent_damage(
            Recipients::Players(Players::You),
            Prevention::NextTimeAllBut(1),
            Some(UNBLOCKED_CREATURE),
            PreventSide::To,
            true,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
