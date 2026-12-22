//! Scenarios for a set that a layer 7 effect finds by a keyword, for effects that add every
//! basic land type and for effects that keep a creature from blocking, each checked again once
//! its duration ends ([CR 611](https://yawgatog.com/resources/magic-rules/#R611)).

use vellum_engine::card::Subtype;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const GROUND: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const OTHER: &str = props::VANILLA.card;

/// "Creatures you control with flying get +1/+1." applies in layer 7c, once layer 6 has given
/// and taken every keyword ([CR 613.1f], [CR 613.4c]), and to whatever has flying at the moment
/// ([CR 611.3a]).
///
/// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
pub(super) const BONUS_FOR_FLYING: &[Scenario] = &[
    Scenario::new("a creature that gains flying gets the bonus until it loses flying again")
        .interaction(&[names::JUMP])
        .battlefield(P0, &[names::AIR_NOMAD_LEGACY, GROUND, FLIER, names::ISLAND])
        .battlefield(P1, &[FLIER])
        .hand(P0, &[names::JUMP])
        .actions(&[
            ME.pt(GROUND, 2, 2),
            ME.pt(FLIER, 4, 2),
            THEM.pt(FLIER, 3, 1),
            ME.casts(names::JUMP),
            ME.targets(GROUND),
            Resolve,
            ME.pt(GROUND, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(GROUND, 2, 2),
            ME.pt(FLIER, 4, 2),
        ]),
    Scenario::new("a creature that loses flying loses the bonus")
        .interaction(&[names::RADJAN_SPIRIT])
        .battlefield(P0, &[names::AIR_NOMAD_LEGACY, names::RADJAN_SPIRIT, FLIER])
        .actions(&[
            ME.pt(FLIER, 4, 2),
            ME.activates(names::RADJAN_SPIRIT, 0),
            ME.targets(FLIER),
            Resolve,
            ME.pt(FLIER, 3, 1),
            ME.pt(names::RADJAN_SPIRIT, 3, 2),
        ]),
];

/// A land that gains every basic land type keeps its own land type and its printed abilities,
/// and has the mana abilities of all five until the effect ends ([CR 305.7]).
///
/// [CR 305.7]: https://yawgatog.com/resources/magic-rules/#R3057
pub(super) const EVERY_BASIC_LAND_TYPE: &[Scenario] = &[
    Scenario::new("a Town gains the five basic land types, stays a Town and loses them again")
        .interaction(&[names::ADVENTURERS_INN])
        .battlefield(P0, &[names::ADVENTURERS_INN, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::FOREST])
        .hand(P0, &[names::ENERGYBENDING])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .actions(&[
            ME.casts(names::ENERGYBENDING),
            Resolve,
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Town, true),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Plains, true),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Island, true),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Swamp, true),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Mountain, true),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Forest, true),
            ME.has_subtype(names::ISLAND, Subtype::Mountain, true),
            THEM.has_subtype(names::FOREST, Subtype::Island, false),
            advance_to(2, TurnStep::PrecombatMain),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Town, true),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Plains, false),
            ME.has_subtype(names::ADVENTURERS_INN, Subtype::Forest, false),
            ME.has_subtype(names::ISLAND, Subtype::Island, true),
            ME.has_subtype(names::ISLAND, Subtype::Mountain, false),
        ]),
    Scenario::new("Islands with every basic land type pay {W}{W} and the Inn still makes {C}")
        .interaction(&[
            names::ADVENTURERS_INN,
            names::MANA_CRYPT,
            names::GLARING_FLESHRAKER,
        ])
        .battlefield(
            P0,
            &[
                names::MANA_CRYPT,
                names::ADVENTURERS_INN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(
            P0,
            &[names::ENERGYBENDING, names::GLARING_FLESHRAKER, FLIER],
        )
        .actions(&[
            ME.casts(names::ENERGYBENDING),
            Resolve,
            // {2}{C}: only the Inn makes {C}.
            ME.casts(names::GLARING_FLESHRAKER),
            Resolve,
            ME.controls(names::GLARING_FLESHRAKER, 1),
            ME.tapped(names::ADVENTURERS_INN, 1),
            ME.casts(FLIER),
            Resolve,
            ME.controls(FLIER, 1),
        ]),
];

/// "Target creature can't block this turn." is a restriction on that creature ([CR 509.1b]),
/// whoever controls it, until the turn ends.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
pub(super) const CANT_BLOCK_THIS_TURN: &[Scenario] = &[
    Scenario::new("the targeted creature can't block this turn and can on a later turn")
        .battlefield(P0, &[names::MOUNTAIN, GROUND])
        .battlefield(P1, &[FLIER, OTHER])
        .hand(P0, &[names::JETS_BRAINWASHING])
        .library(P0, &[names::MOUNTAIN; 3])
        .library(P1, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(names::JETS_BRAINWASHING),
            ME.targets(FLIER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            // The other creature or no block.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            THEM.deciding(DecisionKind::Blocker, 3),
        ]),
    Scenario::new("the restriction follows the creature to a new controller")
        .interaction(&[names::TRADE_THE_HELM])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                FLIER,
                GROUND,
            ],
        )
        .battlefield(P1, &[OTHER, props::EQUIPMENT.card])
        .hand(P0, &[names::JETS_BRAINWASHING, names::TRADE_THE_HELM])
        .actions(&[
            ME.casts(names::JETS_BRAINWASHING),
            ME.targets(FLIER),
            Resolve,
            ME.casts(names::TRADE_THE_HELM),
            ME.targets(FLIER),
            ME.targets(props::EQUIPMENT.card),
            Resolve,
            THEM.controls(FLIER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            // The other creature or no block.
            THEM.deciding(DecisionKind::Blocker, 2),
        ]),
];
