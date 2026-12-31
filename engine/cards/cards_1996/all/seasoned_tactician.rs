// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Tactician {2}{W}
//! Creature — Human Advisor, 1/3
//!
//! {3}, Exile the top four cards of your library: The next time a source of your choice would deal
//! damage to you this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonedTactician
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::ExileTop(4)])).effect(
            &prevent_damage(
                Recipients::Players(you()),
                Prevention::NextTime,
                Some(&Filter::Any),
                PreventSide::To,
                false,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
