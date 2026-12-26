//! Loyalty abilities borrowed from other planeswalkers, as Nicol Bolas, Dragon-God has them
//! ([CR 606.2], [CR 613.1f]), and the last loyalty ability it prints.
//!
//! [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, wins};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const BOLAS: &str = names::NICOL_BOLAS_DRAGON_GOD;
const LILIANA: &str = names::LILIANA_DREADHORDE_GENERAL;
const GRISELBRAND: &str = names::GRISELBRAND;
/// Its −2: "Target player sacrifices a creature."
const VEIL: &str = names::LILIANA_OF_THE_VEIL;
const BEAR: &str = props::VANILLA.card;

/// Bolas with enough loyalty for its −8, and one left over.
const LOADED: &[Permanent] = &[Permanent::new(BOLAS).counters(CounterKind::Loyalty, 9)];

pub const SCENARIOS: &[Scenario] = &[
    POD.interaction(&[ADELINE, URZA, REKI])
        .titled(
            "Bolas exiles the first opponent's card and the second opponent's permanent together",
        )
        .battlefield(P0, &[BOLAS])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[names::FOREST])
        .battlefield(P2, &[names::ISLAND])
        .hand(P2, &[names::MOUNTAIN])
        .actions(&[
            ME.activates(BOLAS, 1),
            Resolve,
            THEM.picks(names::FOREST),
            Player(P2).picks(names::ISLAND),
            THEM.has(Zone::Exile, names::FOREST, 1),
            Player(P2).has(Zone::Exile, names::ISLAND, 1),
        ]),
    POD.interaction(&[ADELINE, URZA, REKI])
        .titled("Bolas defeats two opponents together when neither controls a legend")
        .permanents(P0, LOADED)
        .actions(&[ME.activates(BOLAS, 3), Resolve, wins(ME)]),
    // P2 controls P1's Griselbrand. P1 loses and takes it along (CR 800.4a), but the ability has
    // already found who loses, and P2 controlled a legendary creature then.
    POD.interaction(&[ADELINE, URZA, REKI, GRISELBRAND, names::CONTROL_MAGIC])
        .titled("Bolas spares an opponent whose legend leaves with the player who loses")
        .at(3, P2, TurnStep::PrecombatMain)
        .permanents(P0, LOADED)
        .battlefield(P1, &[GRISELBRAND])
        .battlefield(
            P2,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P2, &[names::CONTROL_MAGIC])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            Player(P2).casts(names::CONTROL_MAGIC),
            Resolve,
            Player(P2).controls(GRISELBRAND, 1),
            advance_to(4, TurnStep::PrecombatMain),
            ME.activates(BOLAS, 3),
            Resolve,
            Player(P2).controls(GRISELBRAND, 0),
            Player(P2).controls(names::ISLAND, 4),
            ME.has_loyalty(BOLAS, 1),
        ]),
    Scenario::new("An opponent can exile a card in hand and keep their land")
        .battlefield(P0, &[BOLAS])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[names::FOREST])
        .actions(&[
            ME.activates(BOLAS, 1),
            Resolve,
            THEM.picks(names::FOREST),
            THEM.has(Zone::Exile, names::FOREST, 1),
            THEM.controls(names::PLAINS, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("An opponent can exile their land and keep the card in hand")
        .battlefield(P0, &[BOLAS])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[names::FOREST])
        .actions(&[
            ME.activates(BOLAS, 1),
            Resolve,
            THEM.picks(names::PLAINS),
            THEM.has(Zone::Exile, names::PLAINS, 1),
            THEM.has(Zone::Hand, names::FOREST, 1),
        ]),
    Scenario::new("Nicol Bolas activates an opponent's Liliana's +1 with its own loyalty")
        .interaction(&[LILIANA])
        .battlefield(P0, &[BOLAS])
        .battlefield(P1, &[LILIANA])
        .actions(&[
            // The first ability lent by the only lending effect.
            ME.activates_lent(BOLAS, 0, 0),
            Resolve,
            ME.has_loyalty(BOLAS, 5),
            THEM.has_loyalty(LILIANA, 6),
            // One loyalty ability of Bolas a turn, its own or borrowed (CR 606.3).
            ME.can_activate(BOLAS, false),
        ]),
    Scenario::new("Nicol Bolas pays its own loyalty for a borrowed ability with a target")
        .interaction(&[VEIL])
        .battlefield(P0, &[BOLAS])
        .battlefield(P1, &[VEIL, BEAR])
        .actions(&[
            ME.activates_lent(BOLAS, 0, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.has_loyalty(BOLAS, 2),
            THEM.has_loyalty(VEIL, 3),
        ]),
    Scenario::new("Nicol Bolas alone has no second copy of its own abilities")
        .battlefield(P0, &[BOLAS])
        // Passing, +1 and −3.
        .actions(&[ME.deciding(DecisionKind::Priority, 3)]),
    Scenario::new("Borrowing identical loyalty abilities does not duplicate activation choices")
        .battlefield(P0, &[BOLAS])
        .battlefield(P1, &[BOLAS])
        // The priority decision offers only one activation for identical abilities.
        .actions(&[ME.deciding(DecisionKind::Priority, 3)]),
    Scenario::new("Nicol Bolas's −8 beats an opponent with only a nonlegendary creature")
        .permanents(P0, LOADED)
        .battlefield(P1, &[BEAR])
        .actions(&[ME.activates(BOLAS, 3), Resolve, wins(ME)]),
    Scenario::new("Nicol Bolas's −8 spares an opponent with a legendary creature")
        .interaction(&[GRISELBRAND])
        .permanents(P0, LOADED)
        .battlefield(P1, &[GRISELBRAND])
        .actions(&[
            ME.activates(BOLAS, 3),
            Resolve,
            ME.has_loyalty(BOLAS, 1),
            THEM.controls(GRISELBRAND, 1),
        ]),
    Scenario::new("Nicol Bolas's −8 spares an opponent with a planeswalker")
        .interaction(&[LILIANA])
        .permanents(P0, LOADED)
        .battlefield(P1, &[LILIANA])
        .actions(&[
            ME.activates(BOLAS, 3),
            Resolve,
            ME.has_loyalty(BOLAS, 1),
            THEM.has_loyalty(LILIANA, 6),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(names::NICOL_BOLAS_DRAGON_GOD, SCENARIOS)];
