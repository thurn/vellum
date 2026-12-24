// Generated from the card store by `just card header`: notes go below the end marker.
//! Point the Way {G}
//! Enchantment
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {3}{G}, Sacrifice this enchantment: Search your library for up to X basic land cards, where X is
//! your speed. Put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::PointTheWay
    .abilities(&[
        Ability::start_your_engines(),
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::SACRIFICE])).effect(
            &Effect::Search {
                player: you(),
                filter: BASIC_LAND,
                count: Amount::Speed(Players::You),
                found: Found::OntoBattlefieldTapped,
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
