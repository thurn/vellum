// Generated from the card store by `just card header`: notes go below the end marker.
//! Tazeem Raptor {2}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, you may return a land you control to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TazeemRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            cards_in(Zone::Battlefield, &you(), land()),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::TazeemRaptor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tazeem Raptor returns a land to its owner's hand")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Island],
            )
            .hand(P0, &[SELF])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(Card::Island),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.controls(Card::Island, 0),
                ME.controls(Card::Plains, 3),
            ]),
        Scenario::new("TazeemRaptor returns no land when its controller declines")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Island],
            )
            .hand(P0, &[SELF])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Card::Island, 0),
                ME.controls(Card::Island, 1),
                ME.controls(Card::Plains, 3),
            ]),
    ];
}
