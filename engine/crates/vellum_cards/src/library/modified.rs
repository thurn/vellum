//! Modified creatures ([CR 700.9]): "A permanent is modified if it has one or more counters on
//! it (see rule 122), if it is equipped (see rule 301.5), or if it is enchanted by an Aura that
//! is controlled by that permanent's controller (see rule 303.4)." And multicolored ones
//! ([CR 105.2b]): "A multicolored object is two or more of the five colors."
//!
//! [CR 105.2b]: https://yawgatog.com/resources/magic-rules/#R1052b
//! [CR 700.9]: https://yawgatog.com/resources/magic-rules/#R7009

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const KODAMA: &str = names::KODAMA_OF_THE_WEST_TREE;
const SCIMITAR: &str = props::EQUIPMENT.card;
/// A 2/1, 3/2 when equipped.
const ATTACKER: &str = props::VANILLA.card;
/// A 3/1 to block it, which takes lethal damage from 1.
const BLOCKER: &str = props::FLIER.card;

/// Kodama of the West Tree gives trample to a creature equipped with Leonin Scimitar, which
/// then tramples over a 3/1 blocker for 2, and its combat damage to the player fetches a basic
/// land tapped. Unequipped, the same creature has no trample and deals the player nothing.
pub const MODIFIED: &[Scenario] = &[
    Scenario::new("Kodama of the West Tree gives an equipped creature trample and fetches a land")
        .battlefield(P0, &[KODAMA, SCIMITAR, ATTACKER, names::PLAINS])
        .battlefield(P1, &[BLOCKER])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            ME.targets(ATTACKER),
            Resolve,
            ME.pt(ATTACKER, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ATTACKER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            // The trigger's search, as it resolves in the combat damage step.
            ME.picks_up_to(names::FOREST),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            THEM.has(Zone::Graveyard, BLOCKER, 1),
            ME.tapped(names::FOREST, 1),
        ]),
    Scenario::new("Kodama of the West Tree gives an unmodified creature no trample")
        .battlefield(P0, &[KODAMA, SCIMITAR, ATTACKER, names::PLAINS])
        .battlefield(P1, &[BLOCKER])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ATTACKER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.controls(names::FOREST, 0),
        ]),
];

/// Glass of the Guildpact pumps a green and white creature and not a green one.
pub const MULTICOLORED: &[Scenario] =
    &[
        Scenario::new("Glass of the Guildpact pumps a two-color creature and not a one-color one")
            .battlefield(
                P0,
                &[
                    names::GLASS_OF_THE_GUILDPACT,
                    props::GREEN_WHITE_CREATURE.card,
                    props::GREEN_CREATURE.card,
                ],
            )
            .actions(&[
                ME.pt(props::GREEN_WHITE_CREATURE.card, 4, 4),
                ME.pt(props::GREEN_CREATURE.card, 2, 2),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::KODAMA_OF_THE_WEST_TREE, MODIFIED),
    (names::GLASS_OF_THE_GUILDPACT, MULTICOLORED),
];
