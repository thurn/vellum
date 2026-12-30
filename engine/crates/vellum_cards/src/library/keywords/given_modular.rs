//! Modular that a static ability gives other permanents ([CR 702.43a]): the counters each one
//! enters with, and the ability that passes them on.
//!
//! [CR 702.43a]: https://yawgatog.com/resources/magic-rules/#R70243a

use vellum_card::CounterKind::PlusOne;
use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, stack};

use crate::names;
use crate::tokens::SERVO_TOKEN;

/// "Other nontoken artifact creatures and Vehicles you control have modular 1."
const BLASTER: &str = names::BLASTER_COMBAT_DJ;
const BOOSTER: &str = names::BLASTER_MORALE_BOOSTER;
const COPTER: &str = names::SMUGGLERS_COPTER;
const GALLERY: &str = names::MIRROR_GALLERY;
const GROWTH: &str = names::BATTLEGROWTH;
const JUDGMENT: &str = names::DAY_OF_JUDGMENT;
const SCALES: &str = names::HARDENED_SCALES;
/// A 3/3 artifact creature with indestructible.
const SENTINEL: &str = names::DARKSTEEL_SENTINEL;
const THOPTER: &str = names::ORNITHOPTER;
const ARCEE: &str = names::ARCEE_SHARPSHOOTER;
const COUPE: &str = names::ARCEE_ACROBATIC_COUPE;
const HUMILITY: &str = names::HUMILITY;
/// "Each player returns all artifact cards from their graveyard to the battlefield."
const ROAR: &str = names::ROAR_OF_RECLAMATION;
const STEEL: &str = names::SCULPTING_STEEL;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// "This permanent enters with N +1/+1 counters on it" ([CR 702.43a]), given by an effect that
/// "already exist[s] and would apply to the permanent" ([CR 614.12]).
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
/// [CR 702.43a]: https://yawgatog.com/resources/magic-rules/#R70243a
const ENTERS: &[Scenario] = &[
    Scenario::new(
        "an artifact creature and a Vehicle enter with the counters of modular they are given",
    )
    .interaction(&[COPTER])
    .battlefield(P0, &[BLASTER, PLAINS, PLAINS])
    .hand(P0, &[THOPTER, COPTER])
    .actions(&[
        ME.casts(THOPTER),
        Resolve,
        ME.counters(THOPTER, PlusOne, 1),
        ME.casts(COPTER),
        Resolve,
        ME.counters(COPTER, PlusOne, 1),
    ]),
    // "If a creature has multiple instances of modular, each one works separately" (CR 702.43b).
    Scenario::new("a creature given modular by two permanents enters with both counters")
        .interaction(&[GALLERY])
        .battlefield(P0, &[BLASTER, BLASTER, GALLERY])
        .hand(P0, &[THOPTER])
        .actions(&[ME.casts(THOPTER), Resolve, ME.counters(THOPTER, PlusOne, 2)]),
    Scenario::new("the counters of modular a creature is given are replaced as any others are")
        .interaction(&[SCALES])
        .battlefield(P0, &[BLASTER, SCALES])
        .hand(P0, &[THOPTER])
        .actions(&[ME.casts(THOPTER), Resolve, ME.counters(THOPTER, PlusOne, 2)]),
    Scenario::new("a creature token enters without the modular that nontoken creatures are given")
        .interaction(&[names::SERVO_EXHIBITION])
        .battlefield(P0, &[BLASTER, PLAINS, PLAINS])
        .hand(P0, &[names::SERVO_EXHIBITION])
        .actions(&[
            ME.casts(names::SERVO_EXHIBITION),
            Resolve,
            ME.controls(SERVO_TOKEN, 2),
            ME.counters(SERVO_TOKEN, PlusOne, 0),
        ]),
    // The characteristics are those it enters with: here a copied card's, and a back face's.
    Scenario::new("a permanent that enters as a copy of an artifact creature is given modular")
        .interaction(&[STEEL])
        .battlefield(P0, &[BLASTER, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[THOPTER])
        .hand(P0, &[STEEL])
        .actions(&[
            ME.casts(STEEL),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, THOPTER),
            ME.counters(THOPTER, PlusOne, 1),
            THEM.counters(THOPTER, PlusOne, 0),
        ]),
    Scenario::new("a permanent that enters converted into a Vehicle is given modular")
        .interaction(&[ARCEE])
        .battlefield(P0, &[BLASTER, PLAINS, MOUNTAIN])
        .hand(P0, &[ARCEE])
        .actions(&[
            Action::Cast {
                player: P0,
                card: ARCEE,
                face: FaceIx::BACK,
                costs: Castings::only(0),
            },
            Resolve,
            ME.counters(COUPE, PlusOne, 1),
        ]),
    Scenario::new("an opponent's artifact creature is given no modular")
        .at(2, P1, vellum_engine::TurnStep::PrecombatMain)
        .battlefield(P0, &[BLASTER])
        .hand(P1, &[THOPTER])
        .actions(&[
            THEM.casts(THOPTER),
            Resolve,
            THEM.counters(THOPTER, PlusOne, 0),
        ]),
    // The ruling: "If Blaster, Combat DJ somehow enters the battlefield at the same time as one or
    // more other artifact creatures or Vehicles, none of those creatures or Vehicles will have
    // modular 1 due to Blaster's ability until after they have entered".
    Scenario::new(
        "a creature that enters together with the permanent that gives modular gets none",
    )
    .interaction(&[ROAR])
    .battlefield(P0, &[PLAINS; 7])
    .graveyard(P0, &[BLASTER, THOPTER])
    .hand(P0, &[ROAR])
    .actions(&[
        ME.casts(ROAR),
        Resolve,
        ME.controls(BLASTER, 1),
        ME.counters(THOPTER, PlusOne, 0),
    ]),
    Scenario::new("a permanent that has lost its abilities gives no modular")
        .interaction(&[HUMILITY])
        .battlefield(P0, &[BLASTER, HUMILITY])
        .hand(P0, &[THOPTER])
        .actions(&[ME.casts(THOPTER), Resolve, ME.counters(THOPTER, PlusOne, 0)]),
];

/// "When this permanent is put into a graveyard from the battlefield, you may put a +1/+1 counter on
/// target artifact creature for each +1/+1 counter on this permanent" ([CR 702.43a]).
///
/// [CR 702.43a]: https://yawgatog.com/resources/magic-rules/#R70243a
const DIES: &[Scenario] = &[Scenario::new(
    "a creature that dies with the permanent that gives it modular passes its counters on",
)
.interaction(&[JUDGMENT, SENTINEL])
.battlefield(P0, &[PLAINS; 4])
.permanents(
    P0,
    &[
        Permanent::new(BLASTER),
        Permanent::new(THOPTER).counters(PlusOne, 2),
    ],
)
.battlefield(P1, &[SENTINEL])
.hand(P0, &[JUDGMENT])
.actions(&[
    ME.casts(JUDGMENT),
    Resolve,
    ME.has(Zone::Graveyard, BLASTER, 1),
    stack(1),
    Resolve,
    ME.yes(),
    THEM.counters(SENTINEL, PlusOne, 2),
])];

/// Counters put on a permanent that converts, and moved from it ([CR 122.5]): "it means to
/// remove that counter from the object it's currently on and put it onto a second object."
///
/// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
const MOVES: &[Scenario] = &[
    // The ruling: "Converting into Blaster, Morale Booster from Blaster, Combat DJ does not cause it
    // to get counters from its modular ability."
    Scenario::new("a permanent that converts to a face with modular gets no counters from it")
        .interaction(&[GROWTH])
        .battlefield(P0, &[BLASTER, FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            Resolve,
            ME.controls(BLASTER, 1),
            Resolve,
            ME.controls(BOOSTER, 1),
            ME.counters(BOOSTER, PlusOne, 1),
        ]),
    Scenario::new("a counter that an opponent puts on it doesn't convert it")
        .interaction(&[GROWTH])
        .at(2, P1, vellum_engine::TurnStep::PrecombatMain)
        .battlefield(P0, &[BLASTER])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            THEM.casts(GROWTH),
            Resolve,
            ME.counters(BLASTER, PlusOne, 1),
            stack(0),
            ME.controls(BLASTER, 1),
        ]),
    // The ruling: "If Blaster, Morale Booster has fewer than X +1/+1 counters on it as its activated
    // ability resolves, all of its +1/+1 counters are moved."
    Scenario::new("every counter moves where the permanent has fewer than X")
        .interaction(&[GALLERY])
        .battlefield(P0, &[GALLERY, PLAINS, PLAINS, PLAINS])
        .permanents(
            P0,
            &[Permanent::new(BLASTER).transformed().counters(PlusOne, 2)],
        )
        .actions(&[
            ME.activates(BOOSTER, 2),
            ME.x(3),
            Resolve,
            ME.counters(GALLERY, PlusOne, 2),
            ME.controls(BLASTER, 1),
            ME.counters(BLASTER, PlusOne, 0),
        ]),
    Scenario::new("a permanent that keeps a counter doesn't convert")
        .interaction(&[GALLERY])
        .battlefield(P0, &[GALLERY, PLAINS])
        .permanents(
            P0,
            &[Permanent::new(BLASTER).transformed().counters(PlusOne, 2)],
        )
        .actions(&[
            ME.activates(BOOSTER, 2),
            ME.x(1),
            Resolve,
            ME.counters(GALLERY, PlusOne, 1),
            ME.controls(BOOSTER, 1),
            ME.counters(BOOSTER, PlusOne, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(BLASTER, ENTERS), (BLASTER, DIES), (BLASTER, MOVES)];
