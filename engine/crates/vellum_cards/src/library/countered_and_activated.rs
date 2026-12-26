//! "Whenever a spell or ability you control counters a spell" ([`vellum_card::Act::CountersSpell`],
//! [CR 701.6a]): "To counter a spell or ability means to cancel it, removing it from the stack." And
//! "whenever you activate an ability of an artifact or creature that isn't a mana ability"
//! ([`vellum_card::Trigger::activates_ability_of`]), which asks what the ability's source is and
//! never what it targets.
//!
//! [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const BARAL: &str = names::BARAL_CHIEF_OF_COMPLIANCE;
const CONSTRUCT: &str = names::CRACKDOWN_CONSTRUCT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const SEER: &str = names::VISCERA_SEER;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// Player 1's turn with player 0's Baral out, in which player 1 casts what player 0 counters.
const fn answered(title: &'static str) -> Scenario {
    Scenario::new(title)
        .at(2, P1, TurnStep::PrecombatMain)
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[FOREST, FOREST])
}

/// A spell or ability of its controller that counters a spell, however it says so.
const COUNTERED: &[Scenario] = &[
    answered("Baral draws and then discards after Counterspell counters a spell")
        .battlefield(P0, &[BARAL, ISLAND, ISLAND])
        .hand(P0, &[COUNTERSPELL, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(COUNTERSPELL),
            Resolve,
            ME.yes(),
            ME.picks(MOUNTAIN),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Graveyard, MOUNTAIN, 1),
        ]),
    answered("Baral's controller who declines the card discards nothing")
        .battlefield(P0, &[BARAL, ISLAND, ISLAND])
        .hand(P0, &[COUNTERSPELL, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(COUNTERSPELL),
            Resolve,
            ME.no(),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 1),
            ME.has(Zone::Graveyard, MOUNTAIN, 0),
        ]),
    // Glen Elendra Archmage's activated ability counters, and its source has left as a cost.
    answered("Baral triggers when an activated ability counters a spell")
        .interaction(&[names::GLEN_ELENDRA_ARCHMAGE, BOLT])
        .battlefield(P0, &[BARAL, names::GLEN_ELENDRA_ARCHMAGE, ISLAND])
        .hand(P0, &[MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.activates(names::GLEN_ELENDRA_ARCHMAGE, 0),
            // Persist returns the Archmage.
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 1),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(MOUNTAIN),
            ME.has(Zone::Graveyard, MOUNTAIN, 1),
            ME.life(20),
        ]),
    // Memory Lapse puts the spell elsewhere than the graveyard.
    answered("Baral triggers when the countered spell goes to its owner's library")
        .interaction(&[names::MEMORY_LAPSE])
        .battlefield(P0, &[BARAL, ISLAND])
        .hand(P0, &[names::MEMORY_LAPSE, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(names::MEMORY_LAPSE),
            Resolve,
            THEM.library_top(&[BEARS]),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(MOUNTAIN),
            ME.has(Zone::Graveyard, MOUNTAIN, 1),
        ]),
    // The copy is player 0's although the card copied is player 1's.
    Scenario::new("Baral triggers when a copy his controller made counters a spell")
        .interaction(&[names::TWINCAST])
        .battlefield(P0, &[BARAL, FOREST, FOREST, ISLAND, ISLAND])
        .hand(P0, &[BEARS, names::TWINCAST])
        .library(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEARS),
            THEM.casts(COUNTERSPELL),
            ME.casts(names::TWINCAST),
            Resolve,
            ME.targets(COUNTERSPELL),
            Resolve,
            THEM.has(Zone::Graveyard, COUNTERSPELL, 1),
            stack(2),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, PLAINS, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // Whirlwind Denial counters both of player 1's spells, and each is a counter of its own.
    answered("Baral triggers twice when one spell counters two")
        .interaction(&[names::WHIRLWIND_DENIAL, BOLT])
        .battlefield(P0, &[BARAL, ISLAND, ISLAND])
        .hand(P0, &[names::WHIRLWIND_DENIAL])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(names::WHIRLWIND_DENIAL),
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 2),
            stack(2),
            ME.life(20),
        ]),
];

/// What counters no spell, or is no spell or ability of Baral's controller.
const NOT_COUNTERED: &[Scenario] = &[
    answered("Baral does not trigger when an opponent pays for Mana Leak")
        .interaction(&[names::MANA_LEAK])
        .battlefield(P0, &[BARAL, ISLAND])
        .hand(P0, &[names::MANA_LEAK])
        .battlefield(P1, &[FOREST; 5])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(names::MANA_LEAK),
            Resolve,
            THEM.yes(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.controls(BEARS, 1),
        ]),
    answered("Baral does not trigger when Counterspell fails to counter Carnage Tyrant")
        .interaction(&[names::CARNAGE_TYRANT])
        .battlefield(P0, &[BARAL, ISLAND, ISLAND])
        .hand(P0, &[COUNTERSPELL])
        .battlefield(P1, &[FOREST; 6])
        .hand(P1, &[names::CARNAGE_TYRANT])
        .actions(&[
            THEM.casts(names::CARNAGE_TYRANT),
            ME.casts(COUNTERSPELL),
            // Baral's question would stop the game on the way.
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.controls(names::CARNAGE_TYRANT, 1),
            ME.has(Zone::Graveyard, COUNTERSPELL, 1),
        ]),
    answered("Baral does not trigger when Stifle counters an ability")
        .interaction(&[names::STIFLE, names::STRIP_MINE])
        .battlefield(P0, &[BARAL, ISLAND, PLAINS])
        .hand(P0, &[names::STIFLE])
        .battlefield(P1, &[names::STRIP_MINE])
        .actions(&[
            THEM.activates(names::STRIP_MINE, 1),
            THEM.targets(PLAINS),
            ME.casts(names::STIFLE),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.controls(PLAINS, 1),
        ]),
    // "If a spell or ability you control causes all the targets of a spell to become illegal,
    // that spell doesn't resolve but it's not countered."
    answered("Baral does not trigger when a spell's only target is sacrificed")
        .interaction(&[SEER, BOLT])
        .battlefield(P0, &[BARAL, SEER, props::VANILLA.card])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(props::VANILLA.card),
            ME.activates(SEER, 0),
            ME.picks(props::VANILLA.card),
            Resolve,
            ME.done_picking(),
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 1),
            stack(0),
        ]),
    Scenario::new("Baral does not trigger when an opponent counters a spell")
        .battlefield(P0, &[BARAL, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEARS),
            THEM.casts(COUNTERSPELL),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    POD.titled("Baral does not trigger when one opponent counters another's spell")
        .interaction(&[BOLT, ADELINE, URZA, REKI])
        .battlefield(P0, &[BARAL])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .battlefield(P2, &[ISLAND, ISLAND])
        .hand(P2, &[COUNTERSPELL])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Player(P2).casts(COUNTERSPELL),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.has(Zone::Graveyard, BOLT, 1),
            ME.life(40),
        ]),
];

/// Player 0's Crackdown Construct with `others` beside it.
const fn built(title: &'static str, others: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, others)
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[FOREST, FOREST])
}

/// An ability of an artifact or a creature that its controller activates.
const SOURCES: &[Scenario] = &[
    // Equip targets the Construct, but what counts is that the Equipment is an artifact.
    built(
        "Crackdown Construct grows for an equip ability",
        &[CONSTRUCT, names::BONESPLITTER, PLAINS],
    )
    .interaction(&[names::BONESPLITTER])
    .actions(&[
        ME.activates(names::BONESPLITTER, 1),
        stack(2),
        Resolve,
        ME.pt(CONSTRUCT, 3, 3),
        Resolve,
        ME.pt(CONSTRUCT, 5, 3),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::Upkeep),
        ME.pt(CONSTRUCT, 4, 2),
    ]),
    built(
        "Crackdown Construct grows for a crew ability it is tapped for",
        &[CONSTRUCT, names::SMUGGLERS_COPTER],
    )
    .interaction(&[names::SMUGGLERS_COPTER])
    .actions(&[
        ME.activates(names::SMUGGLERS_COPTER, 2),
        stack(2),
        Resolve,
        ME.tapped(CONSTRUCT, 1),
        ME.pt(CONSTRUCT, 3, 3),
    ]),
    // An artifact creature is one source, not two.
    built(
        "Crackdown Construct grows once for an artifact creature's ability",
        &[CONSTRUCT, names::STEEL_OVERSEER],
    )
    .interaction(&[names::STEEL_OVERSEER])
    .actions(&[
        ME.activates(names::STEEL_OVERSEER, 0),
        stack(2),
        Resolve,
        ME.pt(CONSTRUCT, 3, 3),
        stack(1),
    ]),
    built(
        "Crackdown Construct grows for an ability whose cost sacrificed its source",
        &[CONSTRUCT, SEER],
    )
    .interaction(&[SEER])
    .actions(&[
        ME.activates(SEER, 0),
        ME.picks(SEER),
        ME.has(Zone::Graveyard, SEER, 1),
        stack(2),
        Resolve,
        ME.pt(CONSTRUCT, 3, 3),
    ]),
    // Gideon Blackblade is a creature during his controller's turn.
    built(
        "Crackdown Construct grows for a loyalty ability of a creature",
        &[CONSTRUCT, names::GIDEON_BLACKBLADE],
    )
    .interaction(&[names::GIDEON_BLACKBLADE])
    .actions(&[
        ME.activates(names::GIDEON_BLACKBLADE, 2),
        ME.target_count(0),
        stack(2),
        Resolve,
        ME.pt(CONSTRUCT, 3, 3),
    ]),
];

/// An activation that is none of its controller's of an artifact's or creature's ability.
const OTHER_SOURCES: &[Scenario] = &[
    built(
        "Crackdown Construct ignores the mana abilities of a creature and an artifact",
        &[CONSTRUCT, names::LLANOWAR_ELVES, names::SOL_RING],
    )
    .interaction(&[names::LLANOWAR_ELVES, names::SOL_RING])
    .actions(&[
        ME.activates(names::LLANOWAR_ELVES, 0),
        ME.activates(names::SOL_RING, 0),
        stack(0),
        ME.pt(CONSTRUCT, 2, 2),
    ]),
    built(
        "Crackdown Construct ignores a planeswalker that is no creature",
        &[CONSTRUCT, names::CHANDRA_NOVICE_PYROMANCER],
    )
    .interaction(&[names::CHANDRA_NOVICE_PYROMANCER])
    .actions(&[
        ME.activates(names::CHANDRA_NOVICE_PYROMANCER, 0),
        stack(1),
        Resolve,
        ME.pt(CONSTRUCT, 2, 2),
    ]),
    // The land's ability targets a land, and neither is an artifact or a creature.
    built(
        "Crackdown Construct ignores a land that is sacrificed",
        &[CONSTRUCT, names::STRIP_MINE],
    )
    .interaction(&[names::STRIP_MINE])
    .battlefield(P1, &[FOREST])
    .actions(&[
        ME.activates(names::STRIP_MINE, 1),
        ME.targets(FOREST),
        stack(1),
        Resolve,
        ME.pt(CONSTRUCT, 2, 2),
    ]),
    built(
        "Crackdown Construct ignores a creature card cycled from a hand",
        &[CONSTRUCT],
    )
    .interaction(&[names::STREET_WRAITH])
    .hand(P0, &[names::STREET_WRAITH])
    .actions(&[
        ME.activates(names::STREET_WRAITH, 0),
        stack(1),
        Resolve,
        ME.pt(CONSTRUCT, 2, 2),
    ]),
    built(
        "Crackdown Construct ignores a creature card embalmed from a graveyard",
        &[CONSTRUCT, PLAINS],
    )
    .interaction(&[names::SACRED_CAT])
    .graveyard(P0, &[names::SACRED_CAT])
    .actions(&[
        ME.activates(names::SACRED_CAT, 0),
        stack(1),
        Resolve,
        ME.pt(CONSTRUCT, 2, 2),
    ]),
    built(
        "Crackdown Construct ignores an opponent's creature",
        &[CONSTRUCT],
    )
    .interaction(&[SEER])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P1, &[SEER])
    .actions(&[
        THEM.activates(SEER, 0),
        stack(1),
        Resolve,
        ME.pt(CONSTRUCT, 2, 2),
    ]),
    // Pit Automaton's ability and the exhaust ability are activated; the copy is not.
    built(
        "Crackdown Construct ignores a copy of an activated ability",
        &[
            CONSTRUCT,
            names::PIT_AUTOMATON,
            names::LOOT_THE_PATHFINDER,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
        ],
    )
    .interaction(&[names::PIT_AUTOMATON, names::LOOT_THE_PATHFINDER])
    .actions(&[
        ME.activates(names::PIT_AUTOMATON, 1),
        Resolve,
        Resolve,
        ME.pt(CONSTRUCT, 3, 3),
        ME.activates(names::LOOT_THE_PATHFINDER, 2),
        ME.targets_player(THEM),
        ME.chooses(DecisionKind::TriggerOrder, CONSTRUCT),
        // Of the two triggers, the copy is made first, for the last one ordered.
        Resolve,
        ME.targets_player(THEM),
        advance_to(1, TurnStep::BeginningOfCombat),
        // The ability and its copy each dealt 3 damage.
        THEM.life(14),
        ME.pt(CONSTRUCT, 4, 4),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BARAL, COUNTERED),
    (BARAL, NOT_COUNTERED),
    (CONSTRUCT, SOURCES),
    (CONSTRUCT, OTHER_SOURCES),
];
