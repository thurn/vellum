//! "Whenever players finish voting" ([`vellum_card::Trigger::voting_finished`]) and the opponents
//! who voted for a choice you voted for, or for one you didn't
//! ([`vellum_card::Players::VotingWithYou`]).

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Permanent, Player, Resolve, advance_to, stack};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const ERESTOR: &str = names::ERESTOR_OF_THE_COUNCIL;
const MODEL: &str = names::MODEL_OF_UNITY;
const TEMPEST: &str = names::FATEFUL_TEMPEST;
const VERDICT: &str = names::MOB_VERDICT;
const JUDGMENT: &str = names::COUNCILS_JUDGMENT;
const VAULT_11: &str = names::VAULT_11_VOTERS_DILEMMA;
const DILEMMA: &str = names::PRISONERS_DILEMMA;
const VALEYARD: &str = names::THE_VALEYARD;
const PAST: u8 = 0;
const PRESENT: u8 = 1;
const SILENCE: u8 = 0;

/// Two votes of Fateful Tempest take the first two, and the ability finds the rest.
const LIBRARY: &[&str] = &[
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::PLAINS,
    names::ISLAND,
    names::SWAMP,
    names::FOREST,
];

/// "Each opponent who voted for a choice you voted for creates a Treasure token. You scry X, where X
/// is the number of opponents who voted for a choice you didn't vote for. Draw a card."
const ERESTORS: &[Scenario] = &[
    Scenario::new("Erestor's controller draws without a scry when both players vote alike")
        .interaction(&[TEMPEST])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, ERESTOR],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, LIBRARY)
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P1).chooses_number(PAST),
            stack(1),
            Resolve,
            Player(P1).controls(TREASURE_TOKEN, 1),
            Player(P0).controls(TREASURE_TOKEN, 0),
            Player(P0).has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("Erestor's controller scries 1 and draws when the other player votes apart")
        .interaction(&[TEMPEST])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, ERESTOR],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, LIBRARY)
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P1).chooses_number(PRESENT),
            Resolve,
            Player(P0).picks_up_to(names::PLAINS),
            Player(P1).controls(TREASURE_TOKEN, 0),
            Player(P0).has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Erestor splits two opponents who voted apart on an opponent's turn")
        .seats(3)
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[TEMPEST])
        .battlefield(P0, &[ERESTOR])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .battlefield(P1, &[names::MOUNTAIN; 3])
        .hand(P1, &[TEMPEST])
        .library(P1, LIBRARY)
        .actions(&[
            Player(P1).casts(TEMPEST),
            Resolve,
            Player(P1).chooses_number(PAST),
            Player(P2).chooses_number(PRESENT),
            Player(P0).chooses_number(PRESENT),
            Resolve,
            Player(P0).picks_up_to(names::PLAINS),
            Player(P1).controls(TREASURE_TOKEN, 0),
            Player(P2).controls(TREASURE_TOKEN, 1),
            Player(P0).has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("an opponent with two votes gets a Treasure and adds to Erestor's scry")
        .interaction(&[TEMPEST, VALEYARD])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, ERESTOR],
        )
        .hand(P0, &[TEMPEST])
        .library(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[VALEYARD])
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P1).chooses_number(PAST),
            Player(P1).chooses_number(PRESENT),
            Resolve,
            Player(P0).picks_up_to(names::PLAINS),
            Player(P1).controls(TREASURE_TOKEN, 1),
            Player(P0).has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Erestor triggers once two players have voted for permanents")
        .interaction(&[JUDGMENT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS, ERESTOR])
        .hand(P0, &[JUDGMENT])
        .library(P0, &[names::ISLAND, names::SWAMP])
        .battlefield(P1, &[names::GRIZZLY_BEARS, names::HILL_GIANT])
        .actions(&[
            Player(P0).casts(JUDGMENT),
            Resolve,
            Player(P0).picks(names::GRIZZLY_BEARS),
            Player(P1).picks(names::GRIZZLY_BEARS),
            Player(P1).has(Zone::Exile, names::GRIZZLY_BEARS, 1),
            Resolve,
            Player(P1).controls(TREASURE_TOKEN, 1),
            Player(P0).has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Erestor compares the secret votes of three players for each other")
        .seats(3)
        .interaction(&[VERDICT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                ERESTOR,
            ],
        )
        .hand(P0, &[VERDICT])
        .library(
            P0,
            &[names::ISLAND, names::SWAMP, names::FOREST, names::PLAINS],
        )
        .actions(&[
            Player(P0).casts(VERDICT),
            Resolve,
            Player(P0).chooses_player(Player(P1)),
            Player(P1).chooses_player(Player(P0)),
            Player(P2).chooses_player(Player(P1)),
            // The vote for P0 has them draw the Island as Mob Verdict resolves.
            Resolve,
            Player(P0).picks_up_to(names::SWAMP),
            Player(P1).controls(TREASURE_TOKEN, 0),
            Player(P2).controls(TREASURE_TOKEN, 1),
            Player(P0).has(Zone::Hand, names::ISLAND, 1),
            Player(P0).has(Zone::Hand, names::FOREST, 1),
        ]),
    // The players have finished voting although each of them voted for no creature.
    Scenario::new("Erestor's controller draws after a secret vote in which both players abstain")
        .interaction(&[VAULT_11])
        .battlefield(P0, &[ERESTOR])
        .permanents(
            P0,
            &[Permanent::new(VAULT_11).counters(CounterKind::Lore, 1)],
        )
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::SWAMP; 4])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            Player(P0).done_picking(),
            Player(P1).done_picking(),
            // Vault 11 has each player draw a card, and then Erestor's ability has P0 draw one.
            Player(P0).has_cards(Zone::Hand, 1),
            stack(1),
            Resolve,
            Player(P0).has_cards(Zone::Hand, 2),
            Player(P1).controls(TREASURE_TOKEN, 0),
        ]),
    Scenario::new("Erestor doesn't trigger on a secret choice that is no vote")
        .interaction(&[DILEMMA])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                ERESTOR,
            ],
        )
        .hand(P0, &[DILEMMA])
        .actions(&[
            Player(P0).casts(DILEMMA),
            Resolve,
            Player(P1).chooses_number(SILENCE),
            Player(P1).life(16),
            stack(0),
            Player(P1).controls(TREASURE_TOKEN, 0),
        ]),
];

/// "You and each opponent who voted for a choice you voted for may scry 2."
const MODELS: &[Scenario] = &[
    Scenario::new("Model of Unity offers a scry to both players who voted alike")
        .interaction(&[TEMPEST])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, MODEL],
        )
        // The land in hand keeps the game in this turn once the ability has resolved.
        .hand(P0, &[TEMPEST, names::ISLAND])
        .library(P0, LIBRARY)
        .library(P1, &[names::FOREST, names::SWAMP, names::ISLAND])
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P1).chooses_number(PAST),
            Resolve,
            Player(P0).no(),
            Player(P1).yes(),
            Player(P1).picks_up_to(names::FOREST),
            Player(P1).done_picking(),
            Player(P0).library_top(&[names::PLAINS, names::ISLAND]),
            Player(P1).library_top(&[names::SWAMP, names::ISLAND, names::FOREST]),
        ]),
    // Nothing tells the two triggers apart, so their controller is not asked for an order.
    Scenario::new("two Models of Unity trigger once each for one vote")
        .interaction(&[TEMPEST])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                MODEL,
                MODEL,
            ],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, LIBRARY)
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P1).chooses_number(PRESENT),
            stack(2),
            Resolve,
            Player(P0).no(),
            Resolve,
            Player(P0).no(),
            stack(0),
        ]),
    Scenario::new("Model of Unity offers no scry to the opponent who voted apart")
        .seats(3)
        .interaction(&[TEMPEST])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, MODEL],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, LIBRARY)
        .library(P1, &[names::FOREST, names::SWAMP, names::ISLAND])
        .library(P2, &[names::PLAINS, names::SWAMP, names::ISLAND])
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PRESENT),
            Player(P1).chooses_number(PAST),
            Player(P2).chooses_number(PRESENT),
            Resolve,
            Player(P0).no(),
            Player(P2).yes(),
            Player(P2).picks_up_to(names::PLAINS),
            Player(P2).done_picking(),
            stack(0),
            Player(P1).library_top(&[names::FOREST]),
            Player(P2).library_top(&[names::SWAMP, names::ISLAND, names::PLAINS]),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ERESTOR, ERESTORS), (MODEL, MODELS)];
