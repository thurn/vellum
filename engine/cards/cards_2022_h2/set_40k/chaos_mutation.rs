// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Mutation {3}{U}{R}
//! Instant
//!
//! Exile any number of target creatures controlled by different players. For each creature exiled
//! this way, its controller reveals cards from the top of their library until they reveal a
//! creature card, puts that card onto the battlefield, then puts the rest on the bottom of their
//! library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutTo, Revealed};

pub static CARD: CardDef = Printed::ChaosMutation
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(u8::MAX, TargetKind::Permanent, creature())
                .different(Quality::Controller),
        )
        .effect(&sequence(&[
            exile(target()),
            for_each_object(
                those(),
                &reveal_until_then(
                    controller_of(Objects::Each),
                    creature(),
                    &Revealed::new(
                        PutTo::Battlefield { tapped: false },
                        LibraryRest::Bottom(LibraryOrder::Random),
                    ),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MUTATION: &str = Card::ChaosMutation;
    const MANA: &[&str] = &[
        Card::Island,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each player whose creature Chaos Mutation exiles gets a new one")
            .seats(3)
            .hand(P0, &[MUTATION])
            .battlefield(P0, MANA)
            .battlefield(P1, &[Card::Ornithopter])
            .battlefield(P2, &[Card::Ornithopter])
            .library(P1, &[Card::Forest, Prop::Vanilla])
            .library(P2, &[Prop::Flier, Card::Forest])
            .actions(&[
                ME.casts(MUTATION),
                ME.target_count(2),
                ME.targets(Card::Ornithopter),
                Resolve,
                Player(P1).controls(Card::Ornithopter, 0),
                Player(P2).controls(Card::Ornithopter, 0),
                Player(P1).has(Zone::Exile, Card::Ornithopter, 1),
                Player(P2).has(Zone::Exile, Card::Ornithopter, 1),
                Player(P1).controls(Prop::Vanilla, 1),
                Player(P2).controls(Prop::Flier, 1),
                Player(P1).has_cards(Zone::Library, 1),
                Player(P2).has_cards(Zone::Library, 1),
            ]),
        Scenario::new("a token that Chaos Mutation exiles is replaced")
            .interaction(&[Card::DragonFodder])
            .hand(P0, &[Card::DragonFodder, MUTATION])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .library(P0, &[Card::Forest, Prop::Vanilla])
            .actions(&[
                ME.casts(Card::DragonFodder),
                Resolve,
                ME.casts(MUTATION),
                ME.target_count(1),
                Resolve,
                ME.controls(Token::GoblinToken.name, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
