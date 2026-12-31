// Generated from the card store by `just card header`: notes go below the end marker.
//! Down for Repairs {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card. Destroy up to one target Attraction that player controls. (It's put into their junkyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DownForRepairs
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::permanent(Filter::Subtype(Subtype::Attraction))
                .controlled_by_target(0)
                .optional(),
        ])
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            destroy(nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIRD: Player = Player(P2);

    /// P0 holds the spell and P1 holds `hand`.
    const fn repairs(title: &'static str, hand: &'static [&'static str]) -> Scenario {
        Scenario::new(title)
            .interaction(&[Card::InformationBooth])
            .hand(P0, &[Card::DownForRepairs])
            .hand(P1, hand)
    }

    const CAST: Action = ME.casts(Card::DownForRepairs);
    const SWAMPS: &[&str] = &[Card::Swamp, Card::Swamp, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        repairs(
            "Down for Repairs discards from and destroys only the chosen opponent's",
            &[Card::GrizzlyBears, Card::SerraAngel, Card::Forest],
        )
        .seats(3)
        .battlefield(P0, SWAMPS)
        .battlefield(P1, &[Card::InformationBooth])
        .battlefield(P2, &[Card::InformationBooth])
        .hand(P2, &[Card::SavannahLions])
        .actions(&[
            CAST,
            ME.targets_player(THEM),
            ME.target_count(1),
            Resolve,
            ME.picks(Card::GrizzlyBears),
            THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            THEM.has(Zone::Hand, Card::Forest, 1),
            THEM.has(Zone::Hand, Card::SerraAngel, 1),
            THEM.has(Zone::Command, Card::InformationBooth, 1),
            THIRD.controls(Card::InformationBooth, 1),
            THIRD.has(Zone::Hand, Card::SavannahLions, 1),
        ]),
        repairs(
            "Down for Repairs may choose no Attraction",
            &[Card::GrizzlyBears],
        )
        .battlefield(P0, SWAMPS)
        .battlefield(P1, &[Card::InformationBooth])
        .actions(&[
            CAST,
            ME.target_count(0),
            Resolve,
            THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            THEM.controls(Card::InformationBooth, 1),
        ]),
        repairs(
            "Down for Repairs discards no land and still destroys the Attraction",
            &[Card::Forest, Card::Island],
        )
        .battlefield(P0, SWAMPS)
        .battlefield(P1, &[Card::InformationBooth])
        .actions(&[
            CAST,
            ME.target_count(1),
            Resolve,
            THEM.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.has(Zone::Command, Card::InformationBooth, 1),
        ]),
        // CR 718.6: a stolen Attraction goes to its owner's junkyard, not its controller's.
        repairs(
            "a stolen Attraction destroyed by Down for Repairs goes to its owner's junkyard",
            &[Card::RayOfCommand],
        )
        .seats(3)
        .interaction(&[
            Card::InformationBooth,
            Card::EnsoulArtifact,
            Card::RayOfCommand,
        ])
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Card::Island; 4])
        .battlefield(P2, &[Card::InformationBooth])
        .hand(P0, &[Card::DownForRepairs, Card::EnsoulArtifact])
        .actions(&[
            ME.casts(Card::EnsoulArtifact),
            Resolve,
            ME.passes(),
            THEM.casts(Card::RayOfCommand),
            CAST,
            ME.targets_player(THEM),
            ME.target_count(1),
            Resolve,
            THIRD.has(Zone::Command, Card::InformationBooth, 1),
            THEM.has(Zone::Command, Card::InformationBooth, 0),
        ]),
        // A copy has no Attraction card back, so CR 718.6 does not apply to it.
        Scenario::new("a destroyed copy of an Attraction goes to its owner's graveyard")
            .seats(3)
            .interaction(&[Card::InformationBooth, Card::SculptingSteel])
            .hand(P0, &[Card::DownForRepairs])
            .hand(P1, &[Card::SculptingSteel])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[Card::Island; 3])
            .battlefield(P2, &[Card::InformationBooth])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Island, Card::Island])
            .library(P2, &[Card::Plains, Card::Plains])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::SculptingSteel),
                Resolve,
                THEM.picks_up_to(Card::InformationBooth),
                advance_to(4, TurnStep::PrecombatMain),
                CAST,
                ME.targets_player(THEM),
                ME.target_count(1),
                Resolve,
                THEM.has(Zone::Graveyard, Card::SculptingSteel, 1),
                THEM.has(Zone::Command, Card::InformationBooth, 0),
                THIRD.controls(Card::InformationBooth, 1),
            ]),
        // CR 608.2b: each target is tested on its own.
        repairs(
            "Down for Repairs still destroys the Attraction of a player who gains hexproof",
            &[Card::BlossomingCalm, Card::GrizzlyBears],
        )
        .interaction(&[Card::InformationBooth, Card::BlossomingCalm])
        .battlefield(P0, SWAMPS)
        .battlefield(P1, &[Card::Plains, Card::InformationBooth])
        .actions(&[
            CAST,
            ME.target_count(1),
            THEM.casts(Card::BlossomingCalm),
            Resolve,
            THEM.has(Zone::Hand, Card::GrizzlyBears, 1),
            THEM.has(Zone::Command, Card::InformationBooth, 1),
        ]),
        repairs(
            "Down for Repairs still discards when the Attraction has left",
            &[Card::Boomerang, Card::GrizzlyBears],
        )
        .interaction(&[Card::InformationBooth, Card::Boomerang])
        .battlefield(P0, SWAMPS)
        .battlefield(P1, &[Card::Island, Card::Island, Card::InformationBooth])
        .actions(&[
            CAST,
            ME.target_count(1),
            THEM.casts(Card::Boomerang),
            THEM.targets(Card::InformationBooth),
            Resolve,
            THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            THEM.has(Zone::Command, Card::InformationBooth, 1),
        ]),
        repairs(
            "Down for Repairs still discards when the Attraction changes controller",
            &[Card::GrizzlyBears],
        )
        .seats(3)
        .interaction(&[
            Card::InformationBooth,
            Card::EnsoulArtifact,
            Card::RayOfCommand,
        ])
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Card::InformationBooth])
        .battlefield(P2, &[Card::Island; 4])
        .hand(P0, &[Card::DownForRepairs, Card::EnsoulArtifact])
        .hand(P2, &[Card::RayOfCommand])
        .actions(&[
            ME.casts(Card::EnsoulArtifact),
            Resolve,
            CAST,
            ME.targets_player(THEM),
            ME.target_count(1),
            THIRD.casts(Card::RayOfCommand),
            Resolve,
            THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            THIRD.controls(Card::InformationBooth, 1),
        ]),
        repairs(
            "Down for Repairs does nothing when both targets are illegal",
            &[Card::VeilOfSummer, Card::GrizzlyBears],
        )
        .interaction(&[Card::InformationBooth, Card::VeilOfSummer])
        .battlefield(P0, SWAMPS)
        .battlefield(P1, &[Card::Forest, Card::InformationBooth])
        .library(P1, &[Card::Plains])
        .actions(&[
            CAST,
            ME.target_count(1),
            THEM.casts(Card::VeilOfSummer),
            Resolve,
            THEM.has(Zone::Hand, Card::GrizzlyBears, 1),
            THEM.controls(Card::InformationBooth, 1),
            ME.has(Zone::Graveyard, Card::DownForRepairs, 1),
        ]),
    ];
}
