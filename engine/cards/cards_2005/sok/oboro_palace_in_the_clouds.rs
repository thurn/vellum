// Generated from the card store by `just card header`: notes go below the end marker.
//! Oboro, Palace in the Clouds
//! Legendary Land
//!
//! {T}: Add {U}.
//! {1}: Return Oboro to its owner's hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OboroPalaceInTheClouds
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OBORO: &str = Card::OboroPalaceInTheClouds;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 602.2: the ability can be activated again while the first activation is on the
        // stack, and tapping Oboro has no part in its cost.
        Scenario::new("activates again while the first activation waits")
            .interaction(&[Card::MysticGate])
            .battlefield(P0, &[Card::Island, Card::MysticGate])
            .permanents(P0, &[Permanent::new(OBORO).tapped()])
            .actions(&[
                ME.activates(OBORO, 1),
                ME.activates(OBORO, 1),
                Resolve,
                ME.has(Zone::Hand, OBORO, 1),
                Resolve,
                ME.has(Zone::Hand, OBORO, 1),
            ]),
    ];
}
