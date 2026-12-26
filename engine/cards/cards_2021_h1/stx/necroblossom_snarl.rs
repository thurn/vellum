// Generated from the card store by `just card header`: notes go below the end marker.
//! Necroblossom Snarl
//! Land
//!
//! As this land enters, you may reveal a Swamp or Forest card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Forest),
]);

pub static CARD: CardDef = Printed::NecroblossomSnarl
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNARL: &str = Card::NecroblossomSnarl;
    const SHOWN: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("revealing a Swamp card has it enter untapped")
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
        Scenario::new("a Swamp on the battlefield is not one to reveal")
            .battlefield(P0, &[SHOWN])
            .hand(P0, &[SNARL])
            .actions(&[ME.plays(SNARL), ME.tapped(SNARL, 1)]),
    ];
}
