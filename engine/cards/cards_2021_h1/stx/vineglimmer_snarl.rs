// Generated from the card store by `just card header`: notes go below the end marker.
//! Vineglimmer Snarl
//! Land
//!
//! As this land enters, you may reveal a Forest or Island card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Forest),
    Filter::Subtype(Subtype::Island),
]);

pub static CARD: CardDef = Printed::VineglimmerSnarl
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNARL: &str = Card::VineglimmerSnarl;
    const SHOWN: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("revealing a Forest card has it enter untapped")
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
        Scenario::new("a Forest on the battlefield is not one to reveal")
            .battlefield(P0, &[SHOWN])
            .hand(P0, &[SNARL])
            .actions(&[ME.plays(SNARL), ME.tapped(SNARL, 1)]),
    ];
}
