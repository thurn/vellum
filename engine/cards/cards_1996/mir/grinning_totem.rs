// Generated from the card store by `just card header`: notes go below the end marker.
//! Grinning Totem {4}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search target opponent's library for a card and exile it.
//! Then that player shuffles. Until the beginning of your next upkeep, you may play that card. At
//! the beginning of your next upkeep, if you haven't played it, put it into its owner's graveyard.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrinningTotem
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::SearchZones {
                    searcher: Players::You,
                    owner: &target_player(),
                    zones: &[Zone::Library],
                    filter: Filter::Any,
                    count: Amount::Fixed(1),
                    found: Found::Exile,
                    either: false,
                },
                permit_cast(
                    you(),
                    those(),
                    Duration::UntilYourNextUpkeep,
                    CastTerms::PLAIN.played(),
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&put_into_graveyard(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Grinning Totem: an unplayed card goes to its owner's graveyard")
            .battlefield(P0, &[Card::GrinningTotem, Card::Island, Card::Island])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Mountain, Card::Island, Card::Island])
            .actions(&[
                ME.activates(Card::GrinningTotem, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Mountain),
                THEM.has(Zone::Exile, Card::Mountain, 1),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.has(Zone::Graveyard, Card::Mountain, 1),
            ]),
        Scenario::new("Grinning Totem: a land played with it stays")
            .battlefield(P0, &[Card::GrinningTotem, Card::Island, Card::Island])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Mountain, Card::Island, Card::Island])
            .actions(&[
                ME.activates(Card::GrinningTotem, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Card::Mountain),
                ME.plays(Card::Mountain),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(Card::Mountain, 1),
            ]),
    ];
}
