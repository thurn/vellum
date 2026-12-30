// Generated from the card store by `just card header`: notes go below the end marker.
//! Boing! {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand, then roll a six-sided die. If the result is 3 or
//! less, scry a number of cards equal to the result.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::roll_d(6, &[]),
            if_then(
                Condition::Compare(Amount::ThatMany, Comparison::AtMost, Amount::Fixed(3)),
                &Effect::Scry {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIBRARY: &[&str] = &[Card::Plains, Card::Swamp, Card::Forest];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Boing! returns the creature, then a 1 scries one card")
            .rolls(&[1])
            .battlefield(P0, &[Card::Island; 2])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Boing])
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(Card::Boing),
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.picks_up_to(Card::Plains),
                ME.library_top(&[Card::Swamp, Card::Forest]),
            ]),
        Scenario::new("Boing! does not scry on a 4")
            .rolls(&[4])
            .battlefield(P0, &[Card::Island; 2])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Boing])
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(Card::Boing),
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.library_top(LIBRARY),
            ]),
    ];
}
