// Generated from the card store by `just card header`: notes go below the end marker.
//! Surveyor's Scope {2}
//! Artifact
//!
//! {T}, Exile this artifact: Search your library for up to X basic land cards, where X is the
//! number of players who control at least two more lands than you. Put those cards onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SurveyorsScope
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .effect(&Effect::Search {
        player: you(),
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::PlayersWithAtLeastMore(Players::EachPlayer, 2, &LANDS),
        found: Found::OntoBattlefield,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCOPE: &str = Card::SurveyorsScope;
    /// The third player.
    const OTHER: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent with two more lands lets you find one, untapped")
            .battlefield(P0, &[SCOPE, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Plains, Prop::NonbasicLand, Card::Swamp])
            .actions(&[
                ME.activates(SCOPE, 0),
                ME.has(Zone::Exile, SCOPE, 1),
                Resolve,
                // Done, the Plains or the Swamp, and not the nonbasic land.
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(Card::Plains),
                ME.controls(Card::Plains, 1),
                ME.tapped(Card::Plains, 0),
                ME.controls(Card::Swamp, 0),
            ]),
        Scenario::new("an opponent with one more land lets you find none")
            .battlefield(P0, &[SCOPE, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island])
            .library(P0, &[Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(SCOPE, 0),
                Resolve,
                ME.controls(Card::Plains, 0),
                ME.controls(Card::Swamp, 0),
                ME.has_cards(Zone::Library, 2),
                ME.has(Zone::Exile, SCOPE, 1),
            ]),
        Scenario::new("each of three other players is compared with you alone")
            .seats(4)
            .battlefield(P0, &[SCOPE, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P2, &[Card::Swamp, Card::Swamp])
            .battlefield(
                P3,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SCOPE, 0),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(Card::Plains),
                ME.controls(Card::Plains, 2),
                ME.has_cards(Zone::Library, 1),
                OTHER.controls(Card::Swamp, 2),
            ]),
        // Its player finds a land with the first Scope, so nobody has two more for the second.
        Scenario::new("a second Scope counts the lands again as it resolves")
            .battlefield(P0, &[SCOPE, SCOPE, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SCOPE, 0),
                ME.activates(SCOPE, 0),
                Resolve,
                ME.picks_up_to(Card::Plains),
                Resolve,
                ME.controls(Card::Plains, 1),
                ME.has(Zone::Exile, SCOPE, 2),
            ]),
    ];
}
