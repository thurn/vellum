// Generated from the card store by `just card header`: notes go below the end marker.
//! Al-abara's Carpet {5}
//! Artifact
//!
//! {5}, {T}: Prevent all damage that would be dealt to you this turn by attacking creatures without
//! flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GROUNDED_ATTACKERS: Filter = Filter::All(&[
    creature(),
    Filter::Attacking,
    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
]);

pub static CARD: CardDef = Printed::AlAbarasCarpet
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&prevent_damage(
            Recipients::Players(Players::You),
            Prevention::AllFromSources,
            Some(&GROUNDED_ATTACKERS),
            PreventSide::To,
            false,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
