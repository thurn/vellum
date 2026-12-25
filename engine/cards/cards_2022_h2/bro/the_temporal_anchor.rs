// Generated from the card store by `just card header`: notes go below the end marker.
//! The Temporal Anchor {3}{U}{U}{U}
//! Legendary Artifact
//!
//! At the beginning of your upkeep, scry 2.
//! Whenever you choose to put one or more cards on the bottom of your library while scrying, exile
//! that many cards from the bottom of your library.
//! During your turn, you may play cards exiled with The Temporal Anchor.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PLAY_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands: true,
        pay_life: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TheTemporalAnchor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 2)),
        Ability::triggered(&Trigger::scries_to_bottom(Players::You)).effect(&exile_linked(
            bottom_of_library(&Players::You, &Amount::Carried),
        )),
        Ability::rule_change(&PLAY_EXILED).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Scrying a card to the bottom exiles it from the bottom and lets you play it on your turn",
        )
        .battlefield(P0, &[Card::TheTemporalAnchor])
        .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
        .library(P1, &[Card::Island, Card::Island, Card::Island])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.picks_up_to(Card::Island),
            ME.done_picking(),
            Resolve,
            ME.has(Zone::Exile, Card::Island, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(Card::Island),
            ME.controls(Card::Island, 1),
        ]),
        Scenario::new("Scrying two cards to the bottom exiles both")
            .battlefield(P0, &[Card::TheTemporalAnchor])
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Mountain,
                ],
            )
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(Card::Plains),
                Resolve,
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
    ];
}
