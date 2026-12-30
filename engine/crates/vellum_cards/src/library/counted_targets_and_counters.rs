//! "Whenever you cast a spell that targets one or more [of them], put that many counters on this":
//! how many of them the spell targeted as it was cast ([CR 601.2c]). And an activation cost that
//! removes one or more counters, from the permanent or from among several ([CR 118.3]).
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c

use vellum_card::CounterKind::PlusOne;
use vellum_card::ManaColor;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const ARCEE: &str = names::ARCEE_SHARPSHOOTER;
const COUPE: &str = names::ARCEE_ACROBATIC_COUPE;
const JETFIRE: &str = names::JETFIRE_INGENIOUS_SCIENTIST;
const GUARDIAN: &str = names::JETFIRE_AIR_GUARDIAN;
const COPTER: &str = names::SMUGGLERS_COPTER;
const HUMAN: &str = names::GLORY_SEEKER;
const GIANT: &str = names::HILL_GIANT;
const OVERSEER: &str = names::STEEL_OVERSEER;
/// "Two target creatures each get +2/+2 until end of turn."
const TWO_TARGETS: &str = names::SYMBIOSIS;
/// "Put a +1/+1 counter on target creature", twice.
const TWICE: &str = names::COMMON_BOND;
/// "Return target nonland permanent to its owner's hand."
const RETURN: &str = names::DISPERSE;
const UNSUMMON: &str = names::UNSUMMON;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const CONVERTED: Permanent = Permanent::new(ARCEE).transformed();

/// The number is of the different creatures and Vehicles its controller controls that the spell
/// targeted as it was cast.
const COUNTED: &[Scenario] = &[
    Scenario::new("a spell that targets the Vehicle and another creature gives it two counters")
        .interaction(&[TWO_TARGETS, HUMAN])
        .battlefield(P0, &[FOREST, FOREST, HUMAN])
        .permanents(P0, &[CONVERTED])
        .hand(P0, &[TWO_TARGETS])
        .actions(&[
            ME.casts(TWO_TARGETS),
            ME.targets(HUMAN),
            Resolve,
            ME.controls(ARCEE, 1),
            ME.counters(ARCEE, PlusOne, 2),
        ]),
    Scenario::new("a creature that a spell targets twice counts once")
        .interaction(&[TWICE, HUMAN])
        .battlefield(P0, &[FOREST, PLAINS, PLAINS, HUMAN])
        .permanents(P0, &[CONVERTED])
        .hand(P0, &[TWICE])
        .actions(&[
            ME.casts(TWICE),
            ME.targets(HUMAN),
            ME.targets(HUMAN),
            Resolve,
            ME.counters(ARCEE, PlusOne, 1),
        ]),
    Scenario::new("a target that an opponent controls doesn't count")
        .interaction(&[TWO_TARGETS, HUMAN, GIANT])
        .battlefield(P0, &[FOREST, FOREST, HUMAN])
        .permanents(P0, &[CONVERTED])
        .battlefield(P1, &[GIANT])
        .hand(P0, &[TWO_TARGETS])
        .actions(&[
            ME.casts(TWO_TARGETS),
            ME.targets(HUMAN),
            ME.targets(GIANT),
            Resolve,
            ME.counters(ARCEE, PlusOne, 1),
        ]),
    Scenario::new("a target that leaves before the ability resolves still counts")
        .interaction(&[TWO_TARGETS, HUMAN, UNSUMMON])
        .battlefield(P0, &[FOREST, FOREST, HUMAN])
        .permanents(P0, &[CONVERTED])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[TWO_TARGETS])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(TWO_TARGETS),
            ME.targets(HUMAN),
            stack(2),
            THEM.casts(UNSUMMON),
            THEM.targets(HUMAN),
            Resolve,
            ME.has(Zone::Hand, HUMAN, 1),
            Resolve,
            ME.counters(ARCEE, PlusOne, 2),
        ]),
    Scenario::new("a Vehicle that is no creature counts")
        .interaction(&[RETURN, COPTER])
        .battlefield(P0, &[ISLAND, ISLAND, COPTER])
        .permanents(P0, &[CONVERTED])
        .hand(P0, &[RETURN])
        .actions(&[
            ME.casts(RETURN),
            ME.targets(COPTER),
            Resolve,
            ME.counters(ARCEE, PlusOne, 1),
        ]),
];

/// The payer takes at least one counter and any number of them, and "that much" is how many. An
/// ability activated twice converts its permanent once ([CR 701.28f]).
///
/// [CR 701.28f]: https://yawgatog.com/resources/magic-rules/#R70128f
const REMOVED: &[Scenario] = &[
    Scenario::new("two activations each deal their own damage and convert the permanent once")
        .interaction(&[GIANT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(ARCEE).counters(PlusOne, 4)])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.activates(ARCEE, 0),
            ME.x(1),
            ME.targets(GIANT),
            ME.counters(ARCEE, PlusOne, 3),
            ME.activates(ARCEE, 0),
            ME.x(2),
            ME.targets(GIANT),
            ME.counters(ARCEE, PlusOne, 1),
            Resolve,
            ME.controls(COUPE, 1),
            THEM.controls(GIANT, 1),
            Resolve,
            ME.controls(COUPE, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("a cost of one or more counters can't be paid with none")
        .battlefield(P0, &[ARCEE, MOUNTAIN])
        .hand(P0, &[MOUNTAIN])
        .actions(&[ME.can_activate(ARCEE, false)]),
];

/// The payer chooses which permanents the counters come from, and the player the ability targets gets
/// the mana.
const AMONG: &[Scenario] = &[
    Scenario::new("counters from two artifacts pay for mana together")
        .interaction(&[OVERSEER])
        .permanents(
            P0,
            &[
                Permanent::new(JETFIRE).counters(PlusOne, 1),
                Permanent::new(OVERSEER).counters(PlusOne, 2),
            ],
        )
        .actions(&[
            ME.activates(JETFIRE, 0),
            ME.x(2),
            ME.targets_player(ME),
            ME.picks(JETFIRE),
            ME.counters(JETFIRE, PlusOne, 0),
            ME.counters(OVERSEER, PlusOne, 1),
            Resolve,
            ME.mana(ManaColor::Colorless, 2),
            ME.controls(GUARDIAN, 1),
        ]),
    Scenario::new("the player the ability targets gets the mana")
        .permanents(P0, &[Permanent::new(JETFIRE).counters(PlusOne, 3)])
        .actions(&[
            ME.activates(JETFIRE, 0),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            ME.mana(ManaColor::Colorless, 0),
            THEM.mana(ManaColor::Colorless, 3),
        ]),
    Scenario::new("a counter on a creature that is no artifact doesn't pay")
        .interaction(&[HUMAN])
        .permanents(
            P0,
            &[
                Permanent::new(JETFIRE),
                Permanent::new(HUMAN).counters(PlusOne, 1),
            ],
        )
        // The land to play gives them priority.
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(JETFIRE, false)]),
    // It adapts whether or not it is a creature, and gets no counters where it has one.
    Scenario::new("a Vehicle converts and adapts on an opponent's turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 3])
        .permanents(P0, &[Permanent::new(JETFIRE).transformed()])
        // The active player can respond, so the ability waits on the stack.
        .battlefield(P1, &[names::SWAMP; 3])
        .hand(P1, &[props::FLASH_CREATURE.card])
        .actions(&[
            THEM.passes(),
            ME.activates(GUARDIAN, 1),
            ME.creature(GUARDIAN, false),
            Resolve,
            ME.controls(JETFIRE, 1),
            ME.counters(JETFIRE, PlusOne, 3),
        ]),
    Scenario::new("a Vehicle with a counter converts and gets no more")
        .battlefield(P0, &[ISLAND; 3])
        .permanents(
            P0,
            &[Permanent::new(JETFIRE).transformed().counters(PlusOne, 1)],
        )
        .actions(&[
            ME.activates(GUARDIAN, 1),
            Resolve,
            ME.controls(JETFIRE, 1),
            ME.counters(JETFIRE, PlusOne, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ARCEE, COUNTED), (ARCEE, REMOVED), (JETFIRE, AMONG)];
