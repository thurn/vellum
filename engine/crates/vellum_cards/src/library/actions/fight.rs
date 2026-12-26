//! Fight ([CR 701.14](https://yawgatog.com/resources/magic-rules/#R70114)).

use vellum_engine::state::CounterKind::PlusOne;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const PREY: &str = names::PREY_UPON;
const WURM: &str = names::CRAW_WURM;
const BEARS: &str = names::BALDUVIAN_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const DRAKE: &str = names::WIND_DRAKE;

/// Prey Upon has Craw Wurm, a 6/4, fight Balduvian Bears, a 2/2 ([CR 701.14a]): "Each of those
/// creatures deals damage equal to its power to the other creature." The Bears die and the
/// Wurm, dealt 2, survives. When the caster's Bears are destroyed in response, that target is
/// illegal and neither creature deals damage ([CR 701.14b]): "If one or both creatures are illegal targets
/// for a resolving spell or ability that instructs them to fight, neither of them fights or
/// deals damage."
///
/// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
/// [CR 701.14b]: https://yawgatog.com/resources/magic-rules/#R70114b
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Craw Wurm fights Balduvian Bears: the Bears die and the Wurm survives")
        .battlefield(P0, &[names::FOREST, WURM])
        .hand(P0, &[PREY])
        .library(P0, &[names::FOREST])
        .battlefield(P1, &[BEARS])
        .library(P1, &[names::MOUNTAIN])
        .actions(&[
            // Each target has one candidate, so neither is asked.
            ME.casts(PREY),
            Resolve,
            ME.controls(WURM, 1),
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Prey Upon whose creature dies in response deals no damage")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::FOREST, BEARS])
        .hand(P0, &[PREY])
        .library(P0, &[names::FOREST])
        .battlefield(P1, &[names::MOUNTAIN, DRAKE])
        .hand(P1, &[BOLT])
        .library(P1, &[names::MOUNTAIN])
        .actions(&[
            ME.casts(PREY),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            stack(0),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(DRAKE, 1),
        ]),
];

const REGENT: &str = names::FOE_RAZER_REGENT;
const FEUD: &str = names::BLOOD_FEUD;
const BRAWL: &str = names::TITANIC_BRAWL;
const THREATEN: &str = names::THREATEN;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// A 0/8 creature, which survives each fight here and deals no damage.
const WALL: &str = names::WALL_OF_STONE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// "Whenever a creature you control fights, put two +1/+1 counters on it at the beginning of the
/// next end step": each creature of a fight that took place fought ([CR 701.14a]), whatever
/// damage it dealt, and none did if a target was illegal ([CR 701.14b]). The delayed ability
/// keeps to the creature that fought: whoever controls it by then, and nothing once it has
/// changed zones (see CR 603.7c).
///
/// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
/// [CR 701.14b]: https://yawgatog.com/resources/magic-rules/#R70114b
pub const FIGHTS_SCENARIOS: &[Scenario] = &[
    Scenario::new("Foe-Razer Regent fights as it enters and grows once, at the next end step")
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[REGENT])
        .library(P0, &[FOREST; 3])
        .battlefield(P1, &[WALL])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(REGENT),
            Resolve,
            Resolve,
            ME.yes(),
            // Only the Regent's controller has an ability that hears the fight.
            stack(1),
            Resolve,
            stack(0),
            ME.counters(REGENT, PlusOne, 0),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(REGENT, PlusOne, 2),
            THEM.counters(WALL, PlusOne, 0),
            advance_to(2, TurnStep::End),
            stack(0),
            ME.counters(REGENT, PlusOne, 2),
        ]),
    Scenario::new("Foe-Razer Regent that declines its fight gets no counters")
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[REGENT])
        .library(P0, &[FOREST; 2])
        .battlefield(P1, &[WALL])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts(REGENT),
            Resolve,
            Resolve,
            ME.no(),
            stack(0),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.counters(REGENT, PlusOne, 0),
        ]),
    Scenario::new("Foe-Razer Regent whose target left in response did not fight")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[REGENT])
        .library(P0, &[FOREST; 2])
        .battlefield(P1, &[WALL, PLAINS])
        .hand(P1, &[CLOUDSHIFT])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts(REGENT),
            Resolve,
            ME.passes(),
            THEM.casts(CLOUDSHIFT),
            // Nobody can respond again, so the Regent's ability leaves the stack at once too.
            Resolve,
            THEM.controls(WALL, 1),
            stack(0),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.counters(REGENT, PlusOne, 0),
        ]),
    Scenario::new("Two creatures of one player that fight each other both get counters")
        .interaction(&[FEUD])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, REGENT, WALL,
            ],
        )
        .hand(P0, &[FEUD])
        .library(P0, &[MOUNTAIN; 2])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts(FEUD),
            ME.targets(REGENT),
            Resolve,
            // The Wall, a 0/8, fought though it dealt no damage.
            ME.chooses(DecisionKind::TriggerOrder, REGENT),
            stack(2),
            Resolve,
            Resolve,
            // The end step begins.
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, REGENT),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(REGENT, PlusOne, 2),
            ME.counters(WALL, PlusOne, 2),
        ]),
    Scenario::new("A later fight gives counters to its own creature and not to the first")
        .interaction(&[PREY])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[REGENT, WURM, FOREST, FOREST])
        .hand(P0, &[PREY, PREY])
        .library(P0, &[FOREST; 3])
        .battlefield(P1, &[WALL])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(PREY),
            ME.targets(REGENT),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.counters(REGENT, PlusOne, 2),
            ME.counters(WURM, PlusOne, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(PREY),
            ME.targets(WURM),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(REGENT, PlusOne, 2),
            ME.counters(WURM, PlusOne, 2),
        ]),
    Scenario::new("A creature that died in its fight gets no counters")
        .interaction(&[PREY])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[REGENT, BEARS, FOREST])
        .hand(P0, &[PREY])
        .library(P0, &[FOREST; 3])
        .battlefield(P1, &[WURM])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(PREY),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            // It fought all the same, so the ability triggers.
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.counters(REGENT, PlusOne, 0),
        ]),
    Scenario::new("A creature that left and came back after its fight gets no counters")
        .interaction(&[PREY, CLOUDSHIFT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[REGENT, WURM, FOREST, PLAINS])
        .hand(P0, &[PREY, CLOUDSHIFT])
        .library(P0, &[FOREST; 3])
        .battlefield(P1, &[WALL])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(PREY),
            ME.targets(WURM),
            Resolve,
            Resolve,
            ME.casts(CLOUDSHIFT),
            ME.targets(WURM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.controls(WURM, 1),
            ME.counters(WURM, PlusOne, 0),
            ME.counters(REGENT, PlusOne, 0),
        ]),
    // The Wurm fights during the end step, so its counters wait for the next turn's (see CR
    // 603.7c), when its owner has it back.
    Scenario::new("A creature that fought in the end step gets counters at the next one")
        .interaction(&[THREATEN, BRAWL])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[REGENT, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[THREATEN, BRAWL])
        .library(P0, &[FOREST; 3])
        .battlefield(P1, &[WURM, WALL])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(THREATEN),
            ME.targets(WURM),
            Resolve,
            ME.controls(WURM, 1),
            advance_to(1, TurnStep::End),
            ME.casts(BRAWL),
            ME.targets(WURM),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.counters(WURM, PlusOne, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(2, TurnStep::End),
            THEM.controls(WURM, 1),
            stack(1),
            Resolve,
            THEM.counters(WURM, PlusOne, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(names::PREY_UPON, SCENARIOS), (REGENT, FIGHTS_SCENARIOS)];
