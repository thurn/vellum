// Generated from the card store by `just card header`: notes go below the end marker.
//! Khalni Gem {4}
//! Artifact
//!
//! When this artifact enters, return two lands you control to their owner's hand.
//! {T}: Add two mana of any one color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURN_ONE_LAND: Effect = sequence(&[
    choose(
        you(),
        permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
]);

pub static CARD: CardDef = Printed::KhalniGem
    .abilities(&[
        when_enters(&sequence(&[RETURN_ONE_LAND, RETURN_ONE_LAND])),
        Ability::tap_for_mana(ManaSet::any_color(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
