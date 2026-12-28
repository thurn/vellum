//! "Target opponent skips all combat phases of their next turn" ([CR 614.10]). Whether a combat
//! came is told by what Goblin Rabblemaster makes: "At the beginning of combat on your turn, create a
//! 1/1 red Goblin creature token with haste."
//!
//! [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410

use vellum_engine::TurnStep;
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::{ADELINE, REKI, URZA, attacks};
use crate::{names, props};

pub const RUSE: &str = names::EMPTY_CITY_RUSE;
const RABBLEMASTER: &str = names::GOBLIN_RABBLEMASTER;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
const GOBLIN: &str = "Goblin Token";
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const VAULT: &str = names::TIME_VAULT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// Player 0 can cast the Ruse in turn 1, and player 1 has a Rabblemaster.
const fn ruse(name: &'static str) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[RUSE])
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[RABBLEMASTER])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
}

pub const SKIPPED: &[Scenario] = &[
    // Skipping one combat would leave the other of that turn.
    ruse(
        "both combat phases of an opponent's next turn are skipped, and none of the turn after it",
    )
    .interaction(&[RABBLEMASTER, ASSAULT])
    .battlefield(P1, &[RABBLEMASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P1, &[ASSAULT])
    .actions(&[
        ME.casts(RUSE),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(ASSAULT),
        Resolve,
        advance_to(2, TurnStep::PostcombatMain),
        advance_to(2, TurnStep::End),
        THEM.controls(GOBLIN, 0),
        advance_to(4, TurnStep::BeginningOfCombat),
        stack(1),
        Resolve,
        THEM.controls(GOBLIN, 1),
    ]),
    // Each is about the same turn, so the second does not wait for another.
    ruse("two Ruses skip the combat phases of the same turn")
        .interaction(&[RABBLEMASTER])
        .hand(P0, &[RUSE, RUSE])
        .battlefield(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(RUSE),
            Resolve,
            ME.casts(RUSE),
            Resolve,
            advance_to(2, TurnStep::End),
            THEM.controls(GOBLIN, 0),
            advance_to(4, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            THEM.controls(GOBLIN, 1),
        ]),
    // Player 1 takes turn 2 as an extra turn and turn 3 in turn order.
    ruse("an extra turn is the next turn, whose combat phases are skipped")
        .interaction(&[RABBLEMASTER, VAULT])
        .battlefield(P1, &[RABBLEMASTER, VAULT])
        .actions(&[
            ME.casts(RUSE),
            Resolve,
            ME.passes(),
            // Nobody can respond, so it resolves at once.
            THEM.activates(VAULT, 3),
            advance_to(1, TurnStep::End),
            ME.passes(),
            // They don't skip the extra turn to untap the Vault.
            THEM.done_picking(),
            advance_to(2, TurnStep::End),
            THEM.controls(GOBLIN, 0),
            THEM.passes(),
            THEM.done_picking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            THEM.controls(GOBLIN, 1),
        ]),
    // CR 614.10a: "Anything scheduled for the “next” occurrence of something waits for the first
    // occurrence that isn’t skipped." Player 0 takes turn 2, and player 1 turn 3.
    ruse("a turn that is skipped is not the next turn, so the one after it has no combat phase")
        .interaction(&[RABBLEMASTER, VAULT])
        .battlefield(P1, &[])
        .permanents(
            P1,
            &[Permanent::new(RABBLEMASTER), Permanent::new(VAULT).tapped()],
        )
        .actions(&[
            ME.casts(RUSE),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.picks_up_to(VAULT),
            advance_to(3, TurnStep::End),
            THEM.tapped(VAULT, 0),
            THEM.controls(GOBLIN, 0),
        ]),
    // P1's turn 2 has its combat phase, and only P2's turn 3 has none.
    Scenario::new("only the target opponent of two skips their combat phases")
        .interaction(&[RABBLEMASTER, ADELINE, URZA, REKI])
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[ADELINE])
        .command_zone(P1, &[URZA])
        .command_zone(P2, &[REKI])
        .hand(P0, &[RUSE])
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[RABBLEMASTER])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .library(P2, &[ISLAND; 4])
        .actions(&[
            Player(P0).casts(RUSE),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), Player(P0)),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(38),
            advance_to(3, TurnStep::End),
            Player(P2).controls(GOBLIN, 0),
        ]),
];
