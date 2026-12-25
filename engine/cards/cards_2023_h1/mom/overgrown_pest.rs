// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Pest {2}{G}
//! Creature — Pest, 2/2
//!
//! When this creature enters, look at the top five cards of your library. You may reveal a land or
//! double-faced card from among them and put that card into your hand. Put the rest on the bottom
//! of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvergrownPest
    .abilities(&[when_enters(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::LAND),
            Filter::DoubleFaced,
        ]))),
        LibraryOrder::Random,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PEST: &str = Card::OvergrownPest;

    pub const SCENARIOS: &[Scenario] = &[
        // Sink into Stupor is a modal double-faced card and the fifth card; the sixth card is not
        // looked at.
        Scenario::new("a land and a modal double-faced card may be taken")
            .battlefield(P0, &[Card::Forest; 3])
            .hand(P0, &[PEST])
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Artifact,
                    Card::Island,
                    Prop::Flier,
                    Prop::Removal,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(PEST),
                Resolve,
                Resolve,
                ME.yes(),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::Removal),
                ME.has(Zone::Hand, Prop::Removal, 1),
                ME.has_cards(Zone::Library, 5),
            ]),
    ];
}
