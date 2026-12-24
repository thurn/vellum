//! Summons, the Saga creatures: a Saga is sacrificed once its last chapter has left the stack
//! ([CR 715.4]), however it leaves.
//!
//! [CR 715.4]: https://yawgatog.com/resources/magic-rules/#R7154

use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx, ManaColor};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ODIN: &str = names::SUMMON_PRIMAL_ODIN;
const PROGRESS: &str = names::STEADY_PROGRESS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const ORIGINS: &str = names::ESPER_ORIGINS;
const MADUIN: &str = "Summon: Esper Maduin";
const FENRIR: &str = names::SUMMON_FENRIR;
const TORGAL: &str = names::TORGAL_A_FINE_HOUND;
const TERRA: &str = names::TERRA_MAGICAL_ADEPT;
const ESPER_TERRA: &str = "Esper Terra";
const FRAGMENTS: &str = names::CRYSTAL_FRAGMENTS;
const ALEXANDER: &str = "Summon: Alexander";
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const SCALES: &str = names::HARDENED_SCALES;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const COUNTER: &str = props::INSTANT.card;
const PRINCESS: &str = names::BELOVED_PRINCESS;
const KILLER: &str = names::GIANT_KILLER;
const VINE: &str = names::LEAVES_FROM_THE_VINE;
const PUNK: &str = names::SPIDER_PUNK;

/// Proliferate during combat gives the attacking Summon its last lore counter. It stays an
/// attacker while chapter III is on the stack and is sacrificed once that has resolved.
const ATTACKS: Scenario =
    Scenario::new("A Summon attacks with its last chapter on the stack and is then sacrificed")
        .interaction(&[PROGRESS])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND])
        .hand(P0, &[ODIN, PROGRESS])
        .library(P0, &[SWAMP; 6])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(ODIN),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ODIN),
            ME.casts(PROGRESS),
            Resolve,
            ME.picks_up_to(ODIN),
            stack(1),
            ME.attacking(ODIN, 1),
            Resolve,
            ME.has(Zone::Graveyard, ODIN, 1),
            ME.life(18),
            THEM.life(18),
        ]);

/// Stifle counters chapter III, so the Summon is sacrificed with its effect never done.
const COUNTERED: Scenario = Scenario::new("A Summon whose last chapter is countered is sacrificed")
    .interaction(&[names::STIFLE])
    .battlefield(P0, &[SWAMP; 6])
    .hand(P0, &[ODIN])
    .library(P0, &[SWAMP; 6])
    .library(P1, &[ISLAND; 6])
    .battlefield(P1, &[ISLAND])
    .hand(P1, &[names::STIFLE])
    .actions(&[
        ME.casts(ODIN),
        Resolve,
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(5, TurnStep::PrecombatMain),
        stack(1),
        ME.passes(),
        THEM.casts(names::STIFLE),
        stack(0),
        ME.has(Zone::Graveyard, ODIN, 1),
        ME.life(20),
        THEM.life(20),
    ]);

/// Esper Origins cast for its flashback cost, from a graveyard.
const ORIGINS_AGAIN: Action = Action::Cast {
    player: P0,
    card: ORIGINS,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// "If this spell was cast from a graveyard, exile it, then put it onto the battlefield
/// transformed under its owner's control with a finality counter on it." The spell exiles
/// itself, the card in exile is a new object that enters (see CR 400.7), and it enters as a
/// Saga, so its lore counter comes with the finality counter.
const RETURNS: &[Scenario] = &[
    Scenario::new("Esper Origins cast from a graveyard enters as its Saga with both counters")
        .battlefield(P0, &[FOREST; 4])
        .graveyard(P0, &[ORIGINS])
        .library(P0, &[SWAMP; 4])
        .actions(&[
            ORIGINS_AGAIN,
            Resolve,
            ME.done_picking(),
            ME.life(22),
            ME.controls(MADUIN, 1),
            ME.counters(MADUIN, CounterKind::Finality, 1),
            ME.counters(MADUIN, CounterKind::Lore, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.mana(ManaColor::Green, 2),
        ]),
    Scenario::new("Esper Origins cast from the hand goes to the graveyard")
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[ORIGINS])
        .library(P0, &[SWAMP; 4])
        .actions(&[
            ME.casts(ORIGINS),
            Resolve,
            ME.done_picking(),
            ME.life(22),
            ME.has(Zone::Graveyard, ORIGINS, 1),
            ME.controls(MADUIN, 0),
        ]),
    // The copy was not cast (see CR 707.10), so it only surveils and gains life.
    Scenario::new("A copy of Esper Origins from a graveyard stays a sorcery")
        .interaction(&[names::FORK])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[ORIGINS])
        .hand(P0, &[names::FORK])
        .library(P0, &[SWAMP; 6])
        .actions(&[
            ORIGINS_AGAIN,
            ME.casts(names::FORK),
            Resolve,
            stack(2),
            Resolve,
            ME.done_picking(),
            ME.life(22),
            ME.controls(MADUIN, 0),
            stack(1),
            Resolve,
            ME.done_picking(),
            ME.life(24),
            ME.controls(MADUIN, 1),
        ]),
];

/// Summon: Fenrir's chapter II waits, one turn, for the next creature spell.
const HOWL: &[Scenario] = &[
    Scenario::new("Only the next creature spell enters with the additional counter")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[FENRIR, BEARS, THOPTER])
        .library(P0, &[SWAMP; 6])
        .actions(&[
            ME.casts(FENRIR),
            Resolve,
            Resolve,
            ME.done_picking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(THOPTER),
            stack(2),
            Resolve,
            Resolve,
            ME.pt(THOPTER, 1, 3),
            ME.counters(THOPTER, CounterKind::PlusOne, 1),
            ME.casts(BEARS),
            stack(1),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 0),
        ]),
    // The counters are put on the creature by an effect, so one more joins them.
    Scenario::new("Hardened Scales adds to the additional counter")
        .interaction(&[SCALES])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, SCALES])
        .hand(P0, &[FENRIR, THOPTER])
        .library(P0, &[SWAMP; 6])
        .actions(&[
            ME.casts(FENRIR),
            Resolve,
            Resolve,
            ME.done_picking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            ME.counters(THOPTER, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Chapter III draws for a tie for the greatest power")
        .at(3, P0, TurnStep::Upkeep)
        .permanents(P0, &[Permanent::new(FENRIR).counters(CounterKind::Lore, 2)])
        .battlefield(P1, &[WOLF])
        .library(P0, &[SWAMP; 6])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 2),
        ]),
];

/// Torgal counts the Dogs and Wolves as its ability resolves, and only the first Human
/// creature spell of the turn, judged as each was cast.
const HUMANS: &[Scenario] = &[
    Scenario::new("The first Human creature spell of a turn gets a counter for each Wolf")
        .interaction(&[PRINCESS, KILLER])
        .battlefield(P0, &[PLAINS, PLAINS, TORGAL, WOLF])
        .hand(P0, &[THOPTER, PRINCESS, KILLER])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            ME.counters(THOPTER, CounterKind::PlusOne, 0),
            ME.casts(PRINCESS),
            Resolve,
            Resolve,
            ME.counters(PRINCESS, CounterKind::PlusOne, 2),
            ME.casts(KILLER),
            ME.controls(KILLER, 1),
            ME.counters(KILLER, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("A countered Human creature spell was still the first of the turn")
        .interaction(&[PRINCESS, KILLER])
        .battlefield(P0, &[PLAINS, PLAINS, TORGAL])
        .hand(P0, &[PRINCESS, KILLER])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(PRINCESS),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, PRINCESS, 1),
            ME.casts(KILLER),
            ME.controls(KILLER, 1),
            ME.counters(KILLER, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("A Human creature spell cast before Torgal entered was the first")
        .interaction(&[PRINCESS, KILLER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, FOREST])
        .hand(P0, &[PRINCESS, TORGAL, KILLER])
        .actions(&[
            ME.casts(PRINCESS),
            Resolve,
            ME.casts(TORGAL),
            Resolve,
            ME.casts(KILLER),
            ME.controls(KILLER, 1),
            ME.counters(KILLER, CounterKind::PlusOne, 0),
        ]),
];

/// The Trance ability, then Esper Terra's chapter I on a Saga: the copy entered with one lore
/// counter, and each counter put on it passes a chapter (see CR 715.2b).
pub const LORE: &[Scenario] = &[
    Scenario::new("Two lore counters on a token copy trigger both chapters they pass")
        .interaction(&[VINE])
        .battlefield(
            P0,
            &[
                MOUNTAIN, FOREST, FOREST, FOREST, FOREST, FOREST, TERRA, VINE,
            ],
        )
        .library(P0, &[SWAMP; 20])
        .actions(&[
            ME.activates(TERRA, 1),
            Resolve,
            ME.controls(ESPER_TERRA, 1),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.controls(VINE, 2),
            ME.chooses(DecisionKind::TriggerOrder, VINE),
            ME.chooses(DecisionKind::TriggerOrder, VINE),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            stack(3),
            Resolve,
            Resolve,
            ME.counters(ESPER_TERRA, CounterKind::PlusOne, 1),
            Resolve,
            ME.controls("Food Token", 1),
        ]),
    Scenario::new("The token copy is sacrificed at the next end step though no counter was put")
        .interaction(&[VINE])
        .battlefield(
            P0,
            &[
                MOUNTAIN, FOREST, FOREST, FOREST, FOREST, FOREST, TERRA, VINE,
            ],
        )
        .library(P0, &[SWAMP; 20])
        .actions(&[
            ME.activates(TERRA, 1),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.controls(VINE, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(VINE, 1),
        ]),
    // Hardened Scales is no Saga, so nothing is asked, and the token is sacrificed all the same.
    Scenario::new("A token copy that is no Saga gets no counter and is sacrificed")
        .interaction(&[SCALES])
        .battlefield(
            P0,
            &[
                MOUNTAIN, FOREST, FOREST, FOREST, FOREST, FOREST, TERRA, SCALES,
            ],
        )
        .library(P0, &[SWAMP; 20])
        .actions(&[
            ME.activates(TERRA, 1),
            Resolve,
            Resolve,
            ME.controls(SCALES, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(SCALES, 1),
        ]),
];

/// "Prevent all damage that would be dealt to creatures you control this turn" covers a
/// creature that arrives later (see CR 611.2c), and not the player.
const PREVENTED: &[Scenario] = &[
    Scenario::new("Damage to a creature that arrived after the chapter resolved is prevented")
        .interaction(&[names::SHOCK, ELVES])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, FOREST, FRAGMENTS,
            ],
        )
        .hand(P0, &[BEARS])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[names::SHOCK, names::SHOCK])
        .actions(&[
            ME.activates(FRAGMENTS, 1),
            Resolve,
            ME.controls(ALEXANDER, 1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(names::SHOCK),
            THEM.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, names::SHOCK, 1),
            ME.passes(),
            THEM.casts(names::SHOCK),
            THEM.targets_player(ME),
            ME.life(18),
        ]),
    Scenario::new("Damage that can't be prevented is dealt to the protected creatures")
        .interaction(&[names::SHOCK, PUNK, ELVES])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, FRAGMENTS, BEARS,
            ],
        )
        .battlefield(P1, &[MOUNTAIN, PUNK])
        .hand(P1, &[names::SHOCK])
        .actions(&[
            ME.activates(FRAGMENTS, 1),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(names::SHOCK),
            THEM.targets(BEARS),
            ME.controls(BEARS, 0),
        ]),
];

pub const SUMMONS: &[Scenario] = &[ATTACKS, COUNTERED];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ODIN, SUMMONS),
    (ORIGINS, RETURNS),
    (FENRIR, HOWL),
    (TORGAL, HUMANS),
    (TERRA, LORE),
    (FRAGMENTS, PREVENTED),
];
