//! Rules-library scenarios for a ban on casting that applies "during that player's next turn"
//! ([CR 611.2a]): it changes nothing before that player takes a turn, applies through that whole
//! turn, and ends in its cleanup step. Azor, the Lawbringer's other ability pays an {X} as it
//! resolves ([CR 107.3f]) and reads it twice.
//!
//! [CR 107.3f]: https://yawgatog.com/resources/magic-rules/#R1073f
//! [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::library::multiplayer::{ADELINE, REKI, URZA};
use crate::{names, props};

const DECREE: &str = names::SPHINXS_DECREE;
const AZOR: &str = names::AZOR_THE_LAWBRINGER;
/// An instant for {R}.
const SHOCK: &str = names::SHOCK;
/// A sorcery for {2}{U}.
const DIVINATION: &str = names::DIVINATION;
/// A creature for {1}{G}.
const BEARS: &str = props::GREEN_CREATURE.card;
const VAULT: &str = names::TIME_VAULT;
const REFUGE: &str = names::ALCHEMISTS_REFUGE;
const DUALCASTER: &str = names::DUALCASTER_MAGE;
const PINGER: &str = names::PRODIGAL_PYROMANCER;
const MURDER: &str = names::MURDER;
const CRYSTAL: &str = names::THE_WIND_CRYSTAL;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Whether `player`, who has priority, is offered a cast of `card` from their hand.
const fn may_cast(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Hand,
        card,
        available,
    })
}

/// Player 0 can cast Sphinx's Decree, and player 1 could cast an instant, a sorcery or a creature.
const fn decreed(name: &'static str) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[DECREE])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P1, &[SHOCK, DIVINATION, BEARS])
        .battlefield(P1, &[MOUNTAIN, ISLAND, FOREST])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
}

const DECREES: &[Scenario] = &[
    decreed("A ban for an opponent's next turn applies in that whole turn and no other")
        .interaction(&[SHOCK, DIVINATION])
        .actions(&[
            ME.casts(DECREE),
            Resolve,
            // This turn is not that player's next one.
            ME.passes(),
            may_cast(THEM, SHOCK, true),
            advance_to(2, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, false),
            may_cast(THEM, DIVINATION, false),
            may_cast(THEM, BEARS, true),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            may_cast(THEM, SHOCK, true),
            advance_to(4, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, true),
            may_cast(THEM, DIVINATION, true),
        ]),
    // Both effects are for the one turn, so the turn after it is free (the cards' ruling).
    decreed("Two bans for an opponent's next turn apply to the same turn")
        .interaction(&[SHOCK, DIVINATION])
        .hand(P0, &[DECREE, DECREE])
        .battlefield(P0, &[PLAINS; 4])
        .actions(&[
            ME.casts(DECREE),
            Resolve,
            ME.casts(DECREE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            may_cast(THEM, DIVINATION, false),
            advance_to(4, TurnStep::PrecombatMain),
            may_cast(THEM, DIVINATION, true),
        ]),
    decreed("A ban for an opponent's next turn made in their turn waits for the one after it")
        .interaction(&[SHOCK, DIVINATION, REFUGE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[REFUGE, FOREST, ISLAND, PLAINS, PLAINS])
        .actions(&[
            THEM.passes(),
            ME.activates(REFUGE, 1),
            Resolve,
            THEM.passes(),
            ME.casts(DECREE),
            Resolve,
            may_cast(THEM, SHOCK, true),
            may_cast(THEM, DIVINATION, true),
            advance_to(4, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, false),
            may_cast(THEM, DIVINATION, false),
            advance_to(6, TurnStep::PrecombatMain),
            may_cast(THEM, DIVINATION, true),
        ]),
    // Player 1 skips the turn after this one, so player 0 takes turn 2 as well.
    decreed("A turn an opponent skips is not their next turn")
        .interaction(&[SHOCK, DIVINATION, VAULT])
        .permanents(
            P1,
            &[
                Permanent::new(VAULT).tapped(),
                Permanent::new(MOUNTAIN),
                Permanent::new(ISLAND),
                Permanent::new(FOREST),
            ],
        )
        .battlefield(P1, &[])
        .actions(&[
            ME.casts(DECREE),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.passes(),
            THEM.picks_up_to(VAULT),
            advance_to(2, TurnStep::PrecombatMain),
            ME.passes(),
            may_cast(THEM, SHOCK, true),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.tapped(VAULT, 0),
            may_cast(THEM, SHOCK, false),
            may_cast(THEM, DIVINATION, false),
            advance_to(4, TurnStep::PrecombatMain),
            ME.passes(),
            may_cast(THEM, SHOCK, true),
        ]),
    // Player 1 takes turn 2 as an extra turn and turn 3 in turn order.
    decreed("An extra turn an opponent takes is their next turn")
        .interaction(&[SHOCK, DIVINATION, VAULT])
        .battlefield(P1, &[VAULT, MOUNTAIN, ISLAND, FOREST])
        .actions(&[
            ME.casts(DECREE),
            Resolve,
            ME.passes(),
            THEM.activates(VAULT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.passes(),
            // They don't skip the extra turn to untap the Vault.
            THEM.done_picking(),
            advance_to(2, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, false),
            may_cast(THEM, DIVINATION, false),
            advance_to(2, TurnStep::End),
            THEM.passes(),
            THEM.done_picking(),
            advance_to(3, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, true),
            may_cast(THEM, DIVINATION, true),
        ]),
    // Neither is a cast (see CR 707.10): an ability activated, and a spell copied by one.
    decreed("A ban on casting stops no ability and no copy of a spell")
        .interaction(&[SHOCK, PINGER, DUALCASTER])
        .hand(P0, &[DECREE, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN])
        .hand(P1, &[DUALCASTER, SHOCK])
        .battlefield(P1, &[PINGER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(DECREE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, false),
            THEM.activates(PINGER, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.life(19),
            THEM.passes(),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            THEM.casts(DUALCASTER),
            Resolve,
            Resolve,
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            Resolve,
            THEM.life(18),
        ]),
    // Each opponent's next turn is their own: P1's is turn 2 and P2's is turn 3.
    Scenario::new("Each of two opponents is banned from casting in their own next turn")
        .interaction(&[SHOCK, ADELINE, URZA, REKI])
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[ADELINE])
        .command_zone(P1, &[URZA])
        .command_zone(P2, &[REKI])
        .hand(P0, &[DECREE, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P2, &[SHOCK])
        .battlefield(P2, &[MOUNTAIN])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            Player(P0).casts(DECREE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            may_cast(Player(P1), SHOCK, false),
            Player(P1).passes(),
            may_cast(Player(P2), SHOCK, true),
            Player(P2).passes(),
            may_cast(Player(P0), SHOCK, true),
            advance_to(3, TurnStep::PrecombatMain),
            may_cast(Player(P2), SHOCK, false),
            Player(P2).passes(),
            may_cast(Player(P0), SHOCK, true),
            Player(P0).passes(),
            may_cast(Player(P1), SHOCK, true),
        ]),
];

/// Azor attacks and its trigger resolves, with `lands` to pay for it.
const fn attack(name: &'static str, permanents: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, permanents)
        .library(P0, &[FOREST; 6])
}

const AZORS: &[Scenario] = &[
    // The effect is no part of Azor, which leaves before that turn begins.
    Scenario::new("Azor's ban applies in an opponent's next turn after Azor has left")
        .interaction(&[MURDER, SHOCK])
        .hand(P0, &[AZOR])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[MURDER, SHOCK, BEARS])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, FOREST])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(AZOR),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            Resolve,
            ME.has(Zone::Graveyard, AZOR, 1),
            advance_to(2, TurnStep::PrecombatMain),
            may_cast(THEM, SHOCK, false),
            may_cast(THEM, BEARS, true),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            may_cast(THEM, SHOCK, true),
        ]),
    attack(
        "Azor's attack gains X life and draws X cards for the X paid",
        &[AZOR, PLAINS, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP],
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(AZOR),
        ME.yes(),
        // Six lands pay for an X of 0 to 3.
        ME.deciding(DecisionKind::X, 4),
        ME.x(2),
        ME.life(22),
        ME.has(Zone::Hand, FOREST, 2),
        ME.tapped(SWAMP, 2),
    ]),
    // Paying with an X of 0 is still paying (see CR 118.5).
    attack(
        "Azor's attack can be paid for with an X of 0",
        &[AZOR, PLAINS, ISLAND, ISLAND, SWAMP],
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(AZOR),
        ME.yes(),
        ME.x(0),
        ME.life(20),
        ME.has(Zone::Hand, FOREST, 0),
        ME.tapped(ISLAND, 2),
        ME.tapped(SWAMP, 0),
    ]),
    attack(
        "Azor's attack does nothing for a player who doesn't pay",
        &[AZOR, PLAINS, ISLAND, ISLAND, SWAMP],
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(AZOR),
        ME.no(),
        ME.life(20),
        ME.has(Zone::Hand, FOREST, 0),
        ME.tapped(ISLAND, 0),
    ]),
    // X stays the number paid, whatever the life gained became.
    attack(
        "Azor's attack draws X cards when the life gained is doubled",
        &[AZOR, CRYSTAL, PLAINS, ISLAND, ISLAND, SWAMP, SWAMP],
    )
    .interaction(&[CRYSTAL])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(AZOR),
        ME.yes(),
        ME.x(2),
        ME.life(24),
        ME.has(Zone::Hand, FOREST, 2),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DECREE, DECREES), (AZOR, AZORS)];
