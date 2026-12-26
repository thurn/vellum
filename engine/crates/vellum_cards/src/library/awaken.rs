//! Awaken ([CR 702.113a]) on spells that do something else first: other targets beside the land,
//! copies, cards "with awaken" in a graveyard, and effects that outlast the spell. Coastal
//! Discovery, whose only target is the land, is in [`super::keywords`].
//!
//! [CR 702.113a]: https://yawgatog.com/resources/magic-rules/#R702113a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CLUTCH: &str = names::CLUTCH_OF_CURRENTS;
const TIDECALLER: &str = names::HALIMAR_TIDECALLER;
const ONDU: &str = names::ONDU_RISING;
const FISSURE: &str = names::ENCIRCLING_FISSURE;
const ARBOR: &str = names::DRYAD_ARBOR;
const TWINCAST: &str = names::TWINCAST;
const TREASON: &str = names::ACT_OF_TREASON;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
/// A 2/1 creature.
const BEAR: &str = props::VANILLA.card;
/// A 2/2 creature.
const CUB: &str = props::GREEN_CREATURE.card;

/// A creature that the awakened land can't block.
const FLIER: &str = props::FLIER.card;

/// P0 casts `card` for its awaken cost.
const fn awakens(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// "Return target creature to its owner's hand", then the land.
const TWO_TARGETS: &[Scenario] = &[
    Scenario::new("Clutch of Currents asks for no land at its ordinary price")
        .hand(P0, &[CLUTCH])
        .battlefield(P0, &[ISLAND; 5])
        .battlefield(P1, &[BEAR, CUB])
        .actions(&[
            ME.casts(CLUTCH),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Hand, BEAR, 1),
            ME.creature(ISLAND, false),
        ]),
    Scenario::new("Clutch of Currents returns a creature and awakens a land")
        .hand(P0, &[CLUTCH])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
        .battlefield(P1, &[BEAR, CUB])
        .actions(&[
            awakens(CLUTCH),
            ME.targets(BEAR),
            ME.targets(FOREST),
            Resolve,
            THEM.has(Zone::Hand, BEAR, 1),
            ME.counters(FOREST, CounterKind::PlusOne, 3),
            ME.pt(FOREST, 3, 3),
        ]),
    // CR 608.2b: "Illegal targets, if any, won't be affected by parts of a resolving spell's
    // effect for which they're illegal." The other target is still affected.
    Scenario::new("Clutch of Currents awakens the land after its creature has left")
        .interaction(&[names::UNSUMMON])
        .hand(P0, &[CLUTCH])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
        .battlefield(P1, &[BEAR, CUB, ISLAND])
        .hand(P1, &[names::UNSUMMON])
        .actions(&[
            awakens(CLUTCH),
            ME.targets(BEAR),
            ME.targets(FOREST),
            THEM.casts(names::UNSUMMON),
            THEM.targets(BEAR),
            Resolve,
            THEM.has(Zone::Hand, BEAR, 1),
            ME.pt(FOREST, 3, 3),
        ]),
    Scenario::new("Clutch of Currents returns the creature after its land has left")
        .interaction(&[names::BOOMERANG])
        .hand(P0, &[CLUTCH])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
        .battlefield(P1, &[BEAR, CUB, ISLAND, ISLAND])
        .hand(P1, &[names::BOOMERANG])
        .actions(&[
            awakens(CLUTCH),
            ME.targets(BEAR),
            ME.targets(FOREST),
            THEM.casts(names::BOOMERANG),
            THEM.targets(FOREST),
            stack(0),
            ME.has(Zone::Hand, FOREST, 1),
            THEM.has(Zone::Hand, BEAR, 1),
        ]),
    // Each instance of the word "target" may choose the same object (see CR 115.3). The land is
    // back in its owner's hand before it would awaken.
    Scenario::new("One land creature is both targets of Clutch of Currents and only returns")
        .interaction(&[ARBOR])
        .hand(P0, &[CLUTCH])
        .battlefield(P0, &[ISLAND; 5])
        .permanents(P0, &[Permanent::new(ARBOR)])
        .battlefield(P1, &[BEAR, CUB])
        .actions(&[
            awakens(CLUTCH),
            ME.targets(ARBOR),
            ME.targets(ARBOR),
            Resolve,
            ME.has(Zone::Hand, ARBOR, 1),
            ME.controls(ARBOR, 0),
            THEM.controls(BEAR, 1),
        ]),
    // CR 707.10: a copy of a spell copies "all decisions made for it, including modes, targets,
    // the value of X, and additional or alternative costs."
    Scenario::new("A copy of an awakened Clutch of Currents awakens a land of its own")
        .interaction(&[TWINCAST])
        .hand(P0, &[CLUTCH, TWINCAST])
        .battlefield(P0, &[ISLAND; 7])
        .permanents(P0, &[Permanent::new(FOREST), Permanent::new(PLAINS)])
        .battlefield(P1, &[BEAR, CUB])
        .actions(&[
            awakens(CLUTCH),
            ME.targets(BEAR),
            ME.targets(FOREST),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets(CUB),
            ME.targets(PLAINS),
            Resolve,
            THEM.has(Zone::Hand, CUB, 1),
            THEM.controls(BEAR, 1),
            ME.pt(PLAINS, 3, 3),
            ME.creature(FOREST, false),
            Resolve,
            THEM.has(Zone::Hand, BEAR, 1),
            ME.pt(FOREST, 3, 3),
        ]),
];

/// "Target card with awaken from your graveyard", and "Land creatures you control have flying."
const CARDS_WITH_AWAKEN: &[Scenario] = &[
    Scenario::new("Halimar Tidecaller returns the card with awaken and not another sorcery")
        .interaction(&[CLUTCH])
        .hand(P0, &[TIDECALLER])
        .battlefield(P0, &[ISLAND; 3])
        .graveyard(P0, &[CLUTCH, props::SORCERY.card])
        .graveyard(P1, &[CLUTCH])
        .actions(&[
            ME.casts(TIDECALLER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, CLUTCH, 1),
            ME.has(Zone::Graveyard, props::SORCERY.card, 1),
            THEM.has(Zone::Graveyard, CLUTCH, 1),
        ]),
    Scenario::new("Halimar Tidecaller finds no card with awaken in the graveyard")
        .hand(P0, &[TIDECALLER])
        .battlefield(P0, &[ISLAND; 3])
        .graveyard(P0, &[props::SORCERY.card])
        .actions(&[
            ME.casts(TIDECALLER),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, props::SORCERY.card, 1),
        ]),
    Scenario::new("A creature without flying can't block the land that Halimar Tidecaller lifts")
        .interaction(&[CLUTCH])
        .hand(P0, &[CLUTCH])
        .battlefield(
            P0,
            &[
                TIDECALLER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST,
            ],
        )
        .battlefield(P1, &[BEAR, CUB])
        .actions(&[
            awakens(CLUTCH),
            ME.targets(BEAR),
            ME.targets(FOREST),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FOREST),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
];

/// "Whenever a creature attacks this turn, it gains lifelink until end of turn." See CR 603.7b: the
/// ability has a stated duration, so it triggers each time.
const EACH_ATTACK: &[Scenario] = &[
    Scenario::new("Ondu Rising gives lifelink to the land that it awakened")
        .hand(P0, &[ONDU])
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, FOREST],
        )
        .life(P0, 10)
        .actions(&[
            awakens(ONDU),
            ME.targets(FOREST),
            Resolve,
            ME.pt(FOREST, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FOREST),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(14),
        ]),
    Scenario::new("Ondu Rising gives lifelink to attackers of a later combat too")
        .interaction(&[ASSAULT])
        .hand(P0, &[ONDU, ASSAULT])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEAR, CUB,
            ],
        )
        .life(P0, 10)
        .actions(&[
            ME.casts(ONDU),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEAR),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(12),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CUB),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(14),
        ]),
];

/// A game in P1's turn, in which P0 can answer with Encircling Fissure.
const THEIR_TURN: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P0, &[FISSURE])
    .library(P0, &[PLAINS])
    .library(P1, &[PLAINS]);

/// "Prevent all combat damage that would be dealt this turn by creatures target opponent
/// controls." See CR 611.2c: the effect changes no characteristics, so what counts is who controls
/// the creature as it would deal damage.
const TARGET_OPPONENTS_CREATURES: &[Scenario] = &[
    THEIR_TURN
        .titled("Encircling Fissure prevents the attackers' damage and awakens a land")
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, FOREST],
        )
        .battlefield(P1, &[FLIER])
        .actions(&[
            awakens(FISSURE),
            ME.targets(FOREST),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.pt(FOREST, 2, 2),
            THEM.passes(),
            THEM.attacks_with(FLIER),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    THEIR_TURN
        .titled("Encircling Fissure covers a creature that its opponent takes later in the turn")
        .interaction(&[TREASON])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, CUB])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[TREASON])
        .actions(&[
            THEM.passes(),
            ME.casts(FISSURE),
            THEM.casts(TREASON),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(CUB),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    Scenario::new("Encircling Fissure leaves a creature that its opponent no longer controls")
        .interaction(&[TREASON])
        .hand(P0, &[FISSURE, TREASON])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[CUB])
        .actions(&[
            ME.casts(FISSURE),
            Resolve,
            ME.casts(TREASON),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CUB),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Encircling Fissure lets another opponent's creature deal its damage")
        .seats(3)
        .format(GameFormat::Commander)
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[FLIER])
        .command_zone(P1, &[FLIER])
        .command_zone(P2, &[FLIER])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .library(P2, &[PLAINS, PLAINS])
        .hand(P0, &[FISSURE])
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P1, &[CUB])
        .actions(&[
            Player(P0).casts(FISSURE),
            Player(P0).targets_player(Player(P2)),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(CUB),
            Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(38),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CLUTCH, TWO_TARGETS),
    (TIDECALLER, CARDS_WITH_AWAKEN),
    (ONDU, EACH_ATTACK),
    (FISSURE, TARGET_OPPONENTS_CREATURES),
];
