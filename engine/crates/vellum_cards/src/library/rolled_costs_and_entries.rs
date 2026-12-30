//! Dice rolled as an ability's cost is paid and as a permanent enters: Clay Golem and Neverwinter
//! Hydra. The nonrandom parts of a cost are paid before the roll ([CR 601.2h]), and a permanent that
//! was not cast has an X of 0 ([CR 107.3m]).
//!
//! [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GOLEM: &str = names::CLAY_GOLEM;
const HYDRA: &str = names::NEVERWINTER_HYDRA;
const GUIDE: &str = names::PIXIE_GUIDE;
const DWARF: &str = names::BRAZEN_DWARF;
const RINGS: &str = names::RINGS_OF_BRIGHTHEARTH;
const SEASON: &str = names::DOUBLING_SEASON;
const REANIMATE: &str = names::REANIMATE;
const VANILLA: &str = props::VANILLA.card;
const REMOVAL: &str = props::REMOVAL.card;
const PLUS: CounterKind = CounterKind::PlusOne;

/// A Golem with the mana for its ability twice, against a creature to destroy.
const TWICE: Scenario = Scenario::setup()
    .battlefield(P0, &[GOLEM])
    .permanents(P0, &[Permanent::new(names::FOREST); 12])
    .battlefield(P1, &[VANILLA]);

const PAID: &[Scenario] = &[
    TWICE
        .titled("Clay Golem gets the result of the die rolled to activate it")
        .rolls(&[5])
        .actions(&[
            ME.activates(GOLEM, 0),
            ME.monstrous(GOLEM, false),
            Resolve,
            ME.monstrous(GOLEM, true),
            ME.counters(GOLEM, PLUS, 5),
            ME.targets(VANILLA),
            Resolve,
            THEM.controls(VANILLA, 0),
            ME.pt(GOLEM, 9, 9),
        ]),
    // "If you don't like what you rolled and have another {6} handy, you can respond".
    TWICE
        .titled("a second activation in response makes Clay Golem monstrous first")
        .rolls(&[1, 8])
        .actions(&[
            ME.activates(GOLEM, 0),
            ME.activates(GOLEM, 0),
            Resolve,
            ME.counters(GOLEM, PLUS, 8),
            ME.targets(VANILLA),
            Resolve,
            Resolve,
            stack(0),
            ME.counters(GOLEM, PLUS, 8),
        ]),
    TWICE
        .titled("a monstrous Clay Golem still rolls to activate its ability")
        .interaction(&[DWARF])
        .battlefield(P0, &[GOLEM, DWARF])
        .rolls(&[2, 7])
        .actions(&[
            ME.activates(GOLEM, 0),
            Resolve,
            THEM.life(19),
            Resolve,
            ME.targets(VANILLA),
            Resolve,
            ME.activates(GOLEM, 0),
            Resolve,
            THEM.life(18),
            Resolve,
            stack(0),
            ME.counters(GOLEM, PLUS, 2),
        ]),
    Scenario::new("Clay Golem returned to a hand in response does not become monstrous")
        .battlefield(P0, &[GOLEM, VANILLA])
        .permanents(P0, &[Permanent::new(names::FOREST); 6])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[REMOVAL])
        .rolls(&[6])
        .actions(&[
            ME.activates(GOLEM, 0),
            THEM.casts(REMOVAL),
            THEM.targets(GOLEM),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has(Zone::Hand, GOLEM, 1),
            stack(0),
        ]),
    Scenario::new("five lands do not let Clay Golem's controller roll")
        .battlefield(P0, &[GOLEM])
        .permanents(P0, &[Permanent::new(names::FOREST); 5])
        // The land that could be played gives them priority.
        .hand(P0, &[names::FOREST])
        .actions(&[ME.can_activate(GOLEM, false)]),
    Scenario::new("two Clay Golems keep a result each")
        .battlefield(P0, &[GOLEM])
        .permanents(P0, &[Permanent::new(names::FOREST); 6])
        .battlefield(P1, &[GOLEM])
        .permanents(P1, &[Permanent::new(names::FOREST); 6])
        .rolls(&[3, 6])
        .actions(&[
            ME.activates(GOLEM, 0),
            THEM.activates(GOLEM, 0),
            Resolve,
            THEM.counters(GOLEM, PLUS, 6),
        ]),
];

const PAID_WITH_ADVANTAGE: &[Scenario] = &[
    TWICE
        .titled("Clay Golem's roll ignores the lower of two dice")
        .interaction(&[GUIDE])
        .battlefield(P0, &[GOLEM, GUIDE])
        .rolls(&[3, 7])
        .actions(&[ME.activates(GOLEM, 0), Resolve, ME.counters(GOLEM, PLUS, 7)]),
    // The copy is not activated, so nobody rolls for it, and it has the result of the original.
    TWICE
        .titled("a copy of Clay Golem's ability has the result of the original")
        .interaction(&[RINGS])
        .battlefield(P0, &[GOLEM, RINGS])
        .rolls(&[4])
        .actions(&[
            ME.activates(GOLEM, 0),
            Resolve,
            ME.yes(),
            Resolve,
            ME.monstrous(GOLEM, true),
            ME.counters(GOLEM, PLUS, 4),
        ]),
];

const CAST: Scenario = Scenario::setup()
    .permanents(P0, &[Permanent::new(names::FOREST); 8])
    .hand(P0, &[HYDRA]);

const ENTERED: &[Scenario] = &[
    CAST.titled("Neverwinter Hydra enters with the total of X dice")
        .rolls(&[2, 6, 3])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(3),
            Resolve,
            ME.counters(HYDRA, PLUS, 11),
            ME.pt(HYDRA, 11, 11),
        ]),
    CAST.titled("Neverwinter Hydra cast with X 1 rolls one die")
        .rolls(&[4])
        .actions(&[ME.casts(HYDRA), ME.x(1), Resolve, ME.pt(HYDRA, 4, 4)]),
    CAST.titled("Neverwinter Hydra cast with X 0 rolls nothing and dies")
        .interaction(&[DWARF])
        .battlefield(P0, &[DWARF])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(0),
            Resolve,
            ME.has(Zone::Graveyard, HYDRA, 1),
            stack(0),
            THEM.life(20),
        ]),
];

const ENTERED_WITH_OTHERS: &[Scenario] = &[
    CAST.titled("Neverwinter Hydra ignores the lowest of its dice and one more")
        .interaction(&[GUIDE])
        .battlefield(P0, &[GUIDE])
        .rolls(&[2, 6, 5])
        .actions(&[ME.casts(HYDRA), ME.x(2), Resolve, ME.pt(HYDRA, 11, 11)]),
    CAST.titled("Doubling Season doubles the counters Neverwinter Hydra rolled")
        .interaction(&[SEASON])
        .battlefield(P0, &[SEASON])
        .rolls(&[2, 3])
        .actions(&[ME.casts(HYDRA), ME.x(2), Resolve, ME.pt(HYDRA, 10, 10)]),
    Scenario::new("Neverwinter Hydra put onto the battlefield rolls nothing")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[names::SWAMP])
        .graveyard(P0, &[HYDRA])
        .hand(P0, &[REANIMATE])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.has(Zone::Graveyard, HYDRA, 1),
            ME.controls(HYDRA, 0),
        ]),
    CAST.titled("the dice of Neverwinter Hydra are one roll, heard once for each opponent")
        .interaction(&[DWARF])
        .seats(3)
        .library(P0, &[names::FOREST; 2])
        .library(P1, &[names::FOREST; 2])
        .library(P2, &[names::FOREST; 2])
        .battlefield(P0, &[DWARF])
        .rolls(&[1, 1, 1])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(3),
            Resolve,
            ME.pt(HYDRA, 3, 3),
            Resolve,
            stack(0),
            Player(P1).life(19),
            Player(P2).life(19),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GOLEM, PAID),
    (GOLEM, PAID_WITH_ADVANTAGE),
    (HYDRA, ENTERED),
    (HYDRA, ENTERED_WITH_OTHERS),
];
