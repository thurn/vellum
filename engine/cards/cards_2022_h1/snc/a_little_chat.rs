// Generated from the card store by `just card header`: notes go below the end marker.
//! A Little Chat {1}{U}
//! Instant
//!
//! Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When
//! you do, copy this spell.)
//! Look at the top two cards of your library. Put one of them into your hand and the other on the
//! bottom of your library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ALittleChat
    .abilities(&[Ability::spell().effect(&dig(you(), 2, taken_into_hand(1), LibraryOrder::Any))])
    .casting(&[CastingOption::Casualty(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAT: &str = Card::ALittleChat;
    const CASUALTY: Action = Action::Cast {
        player: P0,
        card: CHAT,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The Elk is sacrificed to pay casualty 1. The copy resolves first and takes Plains
        // from the top two, then the original takes Forest from the next two.
        Scenario::new("Casualty copy resolves first and both dig")
            .battlefield(P0, &[Card::Island, Card::Island, Prop::Vanilla])
            .hand(P0, &[CHAT])
            .library(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .actions(&[
                CASUALTY,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                stack(2),
                Resolve,
                stack(2),
                Resolve,
                ME.picks(Card::Plains),
                ME.has(Zone::Hand, Card::Plains, 1),
                stack(1),
                Resolve,
                ME.picks(Card::Forest),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.library_top(&[Card::Island]),
                ME.has(Zone::Library, Card::Swamp, 1),
                ME.has(Zone::Library, Card::Mountain, 1),
            ]),
        Scenario::new("Without casualty A Little Chat digs once")
            .battlefield(P0, &[Card::Island, Card::Island, Prop::Vanilla])
            .hand(P0, &[CHAT])
            .library(
                P0,
                &[Card::Plains, Card::Swamp, Card::Forest, Card::Mountain],
            )
            .actions(&[
                ME.casts(CHAT),
                stack(1),
                Resolve,
                ME.picks(Card::Plains),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.library_top(&[Card::Forest]),
            ]),
        // The Sentry has power 0, so casualty 1 is not offered and the cast is the plain one.
        Scenario::new("A creature with power zero cannot pay casualty")
            .interaction(&[Card::SnubhornSentry])
            .battlefield(P0, &[Card::Island, Card::Island, Card::SnubhornSentry])
            .hand(P0, &[CHAT])
            .library(P0, &[Card::Plains, Card::Swamp, Card::Forest])
            .actions(&[
                ME.casts(CHAT),
                stack(1),
                Resolve,
                ME.picks(Card::Plains),
                ME.controls(Card::SnubhornSentry, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("A Little Chat puts the last card in hand")
            .battlefield(P0, &[Card::Island; 2])
            .hand(P0, &[CHAT])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(CHAT),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has_cards(Zone::Library, 0),
            ]),
        Scenario::new("Shark Typhoon triggers only once for a spell with casualty")
            .interaction(&[Card::SharkTyphoon])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Card::SharkTyphoon,
                ],
            )
            .hand(P0, &[CHAT])
            .library(P0, &[Card::Forest, Card::Plains, Card::Island, Card::Swamp])
            .actions(&[
                CASUALTY,
                Action::order_trigger(P0, Card::SharkTyphoon, 0),
                stack(3),
                Resolve,
                Resolve,
                ME.picks(Card::Forest),
                Resolve,
                Resolve,
                ME.picks(Card::Island),
                ME.controls("Shark Token", 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
