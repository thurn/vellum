//! What a resolved effect forbids for a turn to a set of creatures or to a player: creatures that
//! can't block, one that entered after the effect began among them, creatures that can't attack,
//! and a target player who can't cast spells ([CR 611.2c]). And a cost reduction for spells of the
//! creature type a permanent's controller chose.
//!
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c

use vellum_card::Castings;
use vellum_card::FaceIx;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const ERUPTION: &str = names::SUNDERING_ERUPTION;
const CHANT: &str = names::ORIMS_CHANT;
const KICKED_CHANT: Action = Action::Cast {
    player: P0,
    card: CHANT,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};
const INCUBATOR: &str = names::URZAS_INCUBATOR;
const CHANGELING: &str = names::AVIAN_CHANGELING;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
/// A Human Assassin with flash for {2}{B}.
const BLADE: &str = props::FLASH_CREATURE.card;
/// An Ogre for {2}{R}.
const OGRE: &str = names::GRAY_OGRE;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Whether `player` can cast `card` from their hand.
const fn can_cast(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Hand,
        card,
        available,
    })
}

/// "Creatures without flying can't block this turn."
pub const CANT_BLOCK: &[Scenario] = &[Scenario::new(
    "neither a creature without flying nor one that enters later can block, and a flier can",
)
.hand(P0, &[ERUPTION])
.battlefield(
    P0,
    &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, GROUND],
)
.hand(P1, &[BLADE])
.battlefield(
    P1,
    &[
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::FOREST,
        GROUND,
        FLIER,
    ],
)
.actions(&[
    ME.casts(ERUPTION),
    ME.targets(names::FOREST),
    Resolve,
    THEM.no(),
    THEM.has(Zone::Graveyard, names::FOREST, 1),
    THEM.casts(BLADE),
    THEM.controls(BLADE, 1),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(GROUND),
    // Done and the flier.
    THEM.deciding(DecisionKind::Blocker, 2),
    THEM.answers(DecisionKind::Blocker, Pick::Done),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.life(18),
])];

/// "Target player can't cast spells this turn. If this spell was kicked, creatures can't attack
/// this turn."
pub const SILENCED: &[Scenario] = &[
    Scenario::new("the player Orim's Chant targets can't cast spells this turn, and others can")
        .interaction(&[BOLT])
        .hand(P0, &[CHANT, BOLT])
        .battlefield(P0, &[names::PLAINS, names::MOUNTAIN, GROUND])
        .hand(P1, &[BLADE])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(CHANT),
            ME.targets_player(THEM),
            Resolve,
            can_cast(ME, BOLT, true),
            // Creatures can attack, as it wasn't kicked.
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            advance_to(2, TurnStep::PrecombatMain),
            can_cast(THEM, BLADE, true),
        ]),
    Scenario::new("a kicked Orim's Chant stops the caster's creatures from attacking too")
        .hand(P0, &[CHANT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, GROUND])
        .actions(&[
            KICKED_CHANT,
            ME.targets_player(THEM),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.tapped(GROUND, 0),
        ]),
    Scenario::new("a kicked Orim's Chant also keeps every creature from attacking")
        .at(2, P1, TurnStep::Upkeep)
        .hand(P0, &[CHANT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(P1, &[BLADE])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP, GROUND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            THEM.passes(),
            KICKED_CHANT,
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            can_cast(THEM, BLADE, false),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.tapped(GROUND, 0),
        ]),
];

/// "Creature spells of the chosen type cost {2} less to cast."
pub const CHOSEN_TYPE_COSTS_LESS: &[Scenario] = &[
    Scenario::new("a creature spell of the chosen type costs {2} less, and another doesn't")
        .interaction(&[OGRE, names::BADLANDS])
        .hand(P0, &[INCUBATOR, BLADE, OGRE])
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::BADLANDS],
        )
        .actions(&[
            ME.casts(INCUBATOR),
            Resolve,
            ME.chooses_named("Human"),
            can_cast(ME, OGRE, false),
            ME.casts(BLADE),
            Resolve,
            ME.controls(BLADE, 1),
        ]),
    Scenario::new("a changeling is of the chosen type, whichever it is")
        .interaction(&[CHANGELING])
        .hand(P0, &[INCUBATOR, CHANGELING, BLADE])
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::PLAINS],
        )
        .actions(&[
            ME.casts(INCUBATOR),
            Resolve,
            ME.chooses_named("Human"),
            ME.casts(CHANGELING),
            Resolve,
            ME.controls(CHANGELING, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ERUPTION, CANT_BLOCK),
    (CHANT, SILENCED),
    (INCUBATOR, CHOSEN_TYPE_COSTS_LESS),
];
