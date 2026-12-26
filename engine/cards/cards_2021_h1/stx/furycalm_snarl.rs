// Generated from the card store by `just card header`: notes go below the end marker.
//! Furycalm Snarl
//! Land
//!
//! As this land enters, you may reveal a Mountain or Plains card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Mountain),
    Filter::Subtype(Subtype::Plains),
]);

pub static CARD: CardDef = Printed::FurycalmSnarl
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNARL: &str = Card::FurycalmSnarl;
    const SHOWN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("revealing a Mountain card has it enter untapped")
            .hand(P0, &[SNARL, SHOWN])
            .actions(&[
                ME.plays(SNARL),
                ME.picks_up_to(SHOWN),
                ME.tapped(SNARL, 0),
                ME.has(Zone::Hand, SHOWN, 1),
            ]),
        Scenario::new("declining to reveal has it enter tapped")
            .hand(P0, &[SNARL, SHOWN])
            .actions(&[ME.plays(SNARL), ME.done_picking(), ME.tapped(SNARL, 1)]),
        Scenario::new("a Mountain on the battlefield is not one to reveal")
            .battlefield(P0, &[SHOWN])
            .hand(P0, &[SNARL])
            .actions(&[ME.plays(SNARL), ME.tapped(SNARL, 1)]),
    ];
}
