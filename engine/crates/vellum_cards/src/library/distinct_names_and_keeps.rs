//! Scenarios for a return of cards with different names ([CR 201.2b]), a search whose found
//! cards an opponent splits ([CR 701.23a]), and a keep of one permanent of each type that one
//! player chooses for everyone ([CR 608.2d]).
//!
//! [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 701.23a]: https://yawgatog.com/resources/magic-rules/#R70123a

use vellum_card::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const EERIE: &str = names::EERIE_ULTIMATUM;
const EMERGENT: &str = names::EMERGENT_ULTIMATUM;
const MYTHOS: &str = names::MYTHOS_OF_SNAPDAX;
const BEARS: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const INSTANT: &str = props::INSTANT.card;
const BLADE: &str = props::FLASH_CREATURE.card;

/// Two copies of a creature card share a name, so only one of them returns, and an instant
/// card is not a permanent card.
const RETURNED: &[Scenario] =
    &[
        Scenario::new("Eerie Ultimatum returns one permanent card of each name")
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .graveyard(P0, &[BEARS, BEARS, ARTIFACT, INSTANT])
            .hand(P0, &[EERIE])
            .actions(&[
                ME.casts(EERIE),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(ARTIFACT),
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has(Zone::Battlefield, ARTIFACT, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, INSTANT, 1),
            ]),
    ];

/// The opponent's card goes back into the library, the other two are cast, and the spell
/// exiles itself.
const SPLIT: &[Scenario] =
    &[
        Scenario::new("Emergent Ultimatum shuffles the opponent's pick back and casts the rest")
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .library(P0, &[BEARS, FLIER, BLADE, names::PLAINS])
            .hand(P0, &[EMERGENT])
            .actions(&[
                ME.casts(EMERGENT),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(FLIER),
                ME.picks_up_to(BLADE),
                THEM.picks(BLADE),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                ME.chooses(DecisionKind::CastOffer, FLIER),
                Resolve,
                Resolve,
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has(Zone::Battlefield, FLIER, 1),
                ME.has(Zone::Library, BLADE, 1),
                ME.has(Zone::Exile, EMERGENT, 1),
            ]),
    ];

/// With no black or red mana spent, each player keeps their own choice. With both spent, the
/// caster chooses which of the opponent's creatures stays.
const KEPT: &[Scenario] = &[
    Scenario::new("Mythos of Snapdax lets each player choose what to keep")
        .battlefield(
            P0,
            &[names::PLAINS, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .battlefield(P1, &[BEARS, FLIER, ARTIFACT, names::ISLAND])
        .hand(P0, &[MYTHOS])
        .actions(&[
            ME.casts(MYTHOS),
            Resolve,
            THEM.chooses(DecisionKind::ChooseObject, BEARS),
            THEM.has(Zone::Battlefield, BEARS, 1),
            THEM.has(Zone::Battlefield, ARTIFACT, 1),
            THEM.has(Zone::Battlefield, names::ISLAND, 1),
            THEM.has(Zone::Graveyard, FLIER, 1),
        ]),
    Scenario::new("Mythos of Snapdax with black and red mana chooses for the opponent")
        .battlefield(
            P0,
            &[names::PLAINS, names::PLAINS, names::SWAMP, names::MOUNTAIN],
        )
        .battlefield(P1, &[BEARS, FLIER, ARTIFACT, names::ISLAND])
        .hand(P0, &[MYTHOS])
        .actions(&[
            ME.casts(MYTHOS),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, FLIER),
            THEM.has(Zone::Battlefield, FLIER, 1),
            THEM.has(Zone::Battlefield, ARTIFACT, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(EERIE, RETURNED), (EMERGENT, SPLIT), (MYTHOS, KEPT)];
