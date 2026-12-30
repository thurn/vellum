// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpectedly Absent {X}{W}{W}
//! Instant
//!
//! Put target nonland permanent into its owner's library just beneath the top X cards of that
//! library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexpectedlyAbsent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&put_into_library(
            target(),
            LibraryPosition::Below(&Amount::X),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::UnexpectedlyAbsent;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Unexpectedly Absent puts the permanent just beneath the top X cards")
            .battlefield(P0, &[Card::Plains; 3])
            .hand(P0, &[CARD_NAME])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Forest, Card::Mountain])
            .actions(&[
                ME.casts(CARD_NAME),
                ME.x(1),
                Resolve,
                THEM.library_top(&[Card::Forest, Prop::Vanilla, Card::Mountain]),
            ]),
        Scenario::new("Unexpectedly Absent puts the permanent on the bottom of a short library")
            .battlefield(P0, &[Card::Plains; 5])
            .hand(P0, &[CARD_NAME])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Forest])
            .actions(&[
                ME.casts(CARD_NAME),
                ME.x(3),
                Resolve,
                THEM.library_top(&[Card::Forest, Prop::Vanilla]),
            ]),
    ];
}
