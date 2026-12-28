// Generated from the card store by `just card header`: notes go below the end marker.
//! Archaeomancer's Map {2}{W}
//! Artifact
//!
//! When this artifact enters, search your library for up to two basic Plains cards, reveal them,
//! put them into your hand, then shuffle.
//! Whenever a land an opponent controls enters, if that player controls more lands than you, you
//! may put a land card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(land()),
)
.whose(Players::EachOpponent);

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    land(),
    Filter::Whose(&Players::You),
])));

/// Their lands are counted as yours are, with "you" read as that player.
const THEY_HAVE_MORE_LANDS: Condition = Condition::Compare(
    Amount::Most(Players::ThatPlayer, &YOUR_LANDS),
    Comparison::MoreThan,
    YOUR_LANDS,
);

pub static CARD: CardDef = Printed::ArchaeomancersMap
    .abilities(&[
        when_enters(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::RevealToHand,
        }),
        Ability::triggered(&OPPONENT_LAND_ENTERS)
            .only_if(&THEY_HAVE_MORE_LANDS)
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), land()),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAP: &str = Card::ArchaeomancersMap;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    const BEAST: &str = Card::BeastWithin;

    /// Player 0 controls one land, player 1 none and player 2 three.
    const UNEVEN: Scenario = Scenario::setup()
        .seats(3)
        .battlefield(P0, &[MAP, ISLAND])
        .hand(P0, &[FOREST])
        .battlefield(P2, &[FOREST, FOREST, FOREST])
        .library(P0, &[Card::Plains; 3])
        .library(P1, &[Card::Plains; 3])
        .library(P2, &[Card::Plains; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        UNEVEN
            .titled("Map counts only the lands of the opponent whose land entered")
            .hand(P1, &[FOREST])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                // Player 2 is ahead, but the land is player 1's first.
                THEM.plays(FOREST),
                stack(0),
                advance_to(3, TurnStep::PrecombatMain),
                Player(P2).plays(Card::Plains),
                stack(1),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.controls(FOREST, 1),
            ]),
        Scenario::new("Map does nothing once that player no longer controls more lands")
            .interaction(&[BEAST])
            .battlefield(P0, &[MAP, FOREST, FOREST, FOREST])
            .hand(P0, &[BEAST, ISLAND])
            .battlefield(P1, &[FOREST, FOREST, FOREST])
            .hand(P1, &[Card::Mountain])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Mountain),
                stack(1),
                ME.casts(BEAST),
                ME.targets(Card::Mountain),
                Resolve,
                // The ability has left the stack without asking about the Island.
                stack(0),
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
    ];
}
