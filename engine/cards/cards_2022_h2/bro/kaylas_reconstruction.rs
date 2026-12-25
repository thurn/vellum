// Generated from the card store by `just card header`: notes go below the end marker.
//! Kayla's Reconstruction {X}{W}{W}{W}
//! Sorcery
//!
//! Look at the top seven cards of your library. Put up to X artifact and/or creature cards with
//! mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put up to X artifact and/or creature cards with mana value 3 or less from among them onto
/// the battlefield." The count is X, whatever the choice's own says.
static TAKE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]),
        mana_value_at_most(3),
    ]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::KaylasReconstruction
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(7),
        take: Taken::ChooseAmount(&TAKE, &Amount::X),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::KaylasReconstruction;
    const BASE: Scenario = Scenario::setup()
        .interaction(&[Card::SolRing, Card::LlanowarElves, Card::MindStone])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P0, &[SPELL])
        .library(
            P0,
            &[
                Card::SolRing,
                Card::LlanowarElves,
                Card::MindStone,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        );

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Kayla's Reconstruction: X of 2 takes no third card")
            .actions(&[
                ME.casts(SPELL),
                ME.x(2),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::SolRing),
                ME.picks_up_to(Card::MindStone),
                ME.controls(Card::SolRing, 1),
                ME.controls(Card::MindStone, 1),
                ME.controls(Card::LlanowarElves, 0),
                ME.has_cards(Zone::Library, 5),
            ]),
        BASE.titled("Kayla's Reconstruction: X of 0 takes nothing")
            .actions(&[
                ME.casts(SPELL),
                ME.x(0),
                Resolve,
                ME.controls(Card::SolRing, 0),
                ME.has_cards(Zone::Library, 7),
            ]),
    ];
}
