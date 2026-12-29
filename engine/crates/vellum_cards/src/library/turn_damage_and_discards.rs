//! Counting players who discarded a card this turn (`Amount::PlayersWho` with
//! `Tally::CardsDiscarded`) and remembering whether a permanent dealt damage to another creature
//! this turn (`Condition::DamagedAnotherCreatureThisTurn`).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::attacks;
use crate::{names, props};

const AZULA: &str = names::AZULA_RUTHLESS_FIREBENDER;
const WOLVERINE: &str = names::WOLVERINE_BEST_THERE_IS;
const BEARS: &str = props::VANILLA.card;
const GUARD: &str = names::PALACE_GUARD;
const FOG_BANK: &str = names::FOG_BANK;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const MIND_ROT: &str = names::MIND_ROT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const PLUS: CounterKind = CounterKind::PlusOne;
const EXPERIENCE: CounterKind = CounterKind::Experience;
const OTHER: Player = Player(P2);

/// `Condition::DamagedAnotherCreatureThisTurn`: damage doubling, recipient leaving, regeneration,
/// prevention, and a new source identity after blinking.
pub const DAMAGED_ANOTHER_CREATURE: &[Scenario] = &[
    Scenario::new("Wolverine doubles combat damage and gets a counter after the blocker dies")
        .interaction(&[GUARD])
        .battlefield(P0, &[WOLVERINE])
        .battlefield(P1, &[GUARD])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLVERINE),
            THEM.chooses(DecisionKind::Blocker, GUARD),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, GUARD, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.counters(WOLVERINE, PLUS, 1),
        ]),
    Scenario::new("Wolverine regenerates from lethal combat damage and still gets a counter")
        .battlefield(P0, &[WOLVERINE, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLVERINE),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            ME.activates(WOLVERINE, 2),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(WOLVERINE, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.counters(WOLVERINE, PLUS, 1),
        ]),
    Scenario::new("Prevented damage does not trigger Wolverine at the end step")
        .interaction(&[FOG_BANK])
        .battlefield(P0, &[WOLVERINE])
        .battlefield(P1, &[FOG_BANK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLVERINE),
            THEM.chooses(DecisionKind::Blocker, FOG_BANK),
            advance_to(1, TurnStep::End),
            ME.counters(WOLVERINE, PLUS, 0),
        ]),
    Scenario::new("Blinking Wolverine gives it a new identity that does not get a counter")
        .interaction(&[GUARD, CLOUDSHIFT])
        .battlefield(P0, &[WOLVERINE, PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .battlefield(P1, &[GUARD])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLVERINE),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, GUARD),
            ME.passes(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, GUARD, 1),
            ME.casts(CLOUDSHIFT),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.counters(WOLVERINE, PLUS, 0),
        ]),
];

/// `Amount::PlayersWho` with `Tally::CardsDiscarded`: counting a player who discarded twice only
/// once, scaling with experience counters, and counting across three players.
pub const DISCARDING_PLAYERS: &[Scenario] = &[
    Scenario::new("Azula counts a player who discarded twice only once and scales with experience")
        .interaction(&[MIND_ROT])
        .battlefield(P0, &[AZULA, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MIND_ROT, SWAMP])
        .hand(P1, &[PLAINS, ISLAND])
        .actions(&[
            ME.casts(MIND_ROT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(PLAINS),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AZULA),
            Action::order_trigger(P0, AZULA, 0),
            ME.no(),
            Resolve,
            ME.player_counters(EXPERIENCE, 1),
            ME.activates(AZULA, 2),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    Scenario::new("Azula counts each discarding player in a three-player game")
        .seats(3)
        .interaction(&[MIND_ROT])
        .battlefield(P0, &[AZULA, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MIND_ROT, SWAMP])
        .hand(P1, &[PLAINS, ISLAND])
        .hand(P2, &[FOREST])
        .actions(&[
            ME.casts(MIND_ROT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(PLAINS),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AZULA),
            attacks(ME, OTHER),
            Action::order_trigger(P0, AZULA, 0),
            ME.yes(),
            Resolve,
            ME.player_counters(EXPERIENCE, 2),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (WOLVERINE, DAMAGED_ANOTHER_CREATURE),
    (AZULA, DISCARDING_PLAYERS),
];
