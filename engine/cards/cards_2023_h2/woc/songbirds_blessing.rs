// Generated from the card store by `just card header`: notes go below the end marker.
//! Songbirds' Blessing {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, reveal cards from the top of your library until you reveal
//! an Aura card. You may put that card onto the battlefield. If you don't, put it into your hand.
//! Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEAL_AURA: Effect = Effect::RevealUntil {
    player: Players::You,
    filter: Filter::Subtype(Subtype::Aura),
    then: Some(&Revealed::new(
        PutTo::BattlefieldOrHand {
            tapped: false,
            only: Types::NONE,
            your_turn: false,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    )),
};

pub static CARD: CardDef = Printed::SongbirdsBlessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo) },
        )
        .effect(&REVEAL_AURA),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLESSING: &str = Card::SongbirdsBlessing;
    const AURA: &str = Card::Pacifism;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Songbirds' Blessing puts a revealed Aura onto the battlefield")
            .interaction(&[AURA])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[BLESSING])
            .library(P0, &[Card::Island, AURA, Card::Forest])
            .actions(&[
                ME.casts(BLESSING),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.controls(AURA, 1),
                ME.has_cards(Zone::Hand, 0),
                ME.has(Zone::Library, Card::Island, 1),
                ME.has(Zone::Library, Card::Forest, 1),
            ]),
        Scenario::new("Songbirds' Blessing puts a declined Aura into hand")
            .interaction(&[AURA])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[BLESSING])
            .library(P0, &[Card::Island, AURA, Card::Forest])
            .actions(&[
                ME.casts(BLESSING),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.controls(AURA, 0),
                ME.has(Zone::Hand, AURA, 1),
                ME.has(Zone::Library, Card::Island, 1),
                ME.has(Zone::Library, Card::Forest, 1),
            ]),
    ];
}
