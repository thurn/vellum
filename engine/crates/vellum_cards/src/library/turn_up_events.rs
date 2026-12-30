//! What a permanent turning face up causes ([CR 708.8](https://yawgatog.com/resources/magic-rules/#R7088)):
//! an ability of it that changes the targets of any number of spells and abilities
//! ([`vellum_card::StackEffect::RetargetAnyOthers`]), a fact that later abilities of the turn read
//! ([`vellum_card::Filter::TurnedUpThisTurn`]), and one more trigger
//! ([`vellum_card::TriggerCause::TurningFaceUp`]). Also a lower cost of the next face-down
//! creature spell, and counters on creatures that enter face down.

use vellum_card::{CounterKind, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

/// A 4/2 with disguise {1}{R}: "When this creature is turned face up, you may choose new targets for
/// any number of other spells and/or abilities."
const BOLTBENDER: &str = names::BOLTBENDER;
/// "Whenever a creature you control that was turned face up this turn deals combat damage to a
/// player, draw a card. {T}: Turn target face-down attacking creature you control face up."
const KAUST: &str = names::KAUST_EYES_OF_THE_GLADE;
/// "{T}: The next face-down creature spell you cast this turn costs {3} less to cast. If turning a
/// face-down permanent face up causes a triggered ability of a permanent you control to trigger,
/// that ability triggers an additional time."
const PROJEKTOR: &str = names::PANOPTIC_PROJEKTOR;
/// "Whenever you cast a colorless creature spell, manifest the top card of your library. Whenever
/// you attack with creatures with total power 6 or greater, you may turn a face-down creature you
/// control face up."
const MASTERY: &str = names::UGINS_MASTERY;
/// "When this enchantment enters, put a flying counter on each face-down creature you control.
/// Face-down creatures you control enter with a flying counter on them. At the beginning of your
/// upkeep, you may cloak the top card of your library."
const ASCENSION: &str = names::VEILED_ASCENSION;
/// "Whenever a permanent you control is turned face up, draw a card."
const PLANS: &str = names::SECRET_PLANS;
/// A 3/1 flier with megamorph {3}{U} and no trigger.
const INTERCEPTOR: &str = names::OJUTAI_INTERCEPTOR;
/// "Target artifact or creature becomes a copy of another target artifact or creature."
const POLYMORPH: &str = names::TRUE_POLYMORPH;
/// "{T}: This creature deals 1 damage to any target."
const SORCERER: &str = names::PRODIGAL_SORCERER;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A sorcery that draws two cards.
const DIVINATION: &str = names::DIVINATION;
/// A 2/1.
const SAMBAR: &str = props::VANILLA.card;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/3.
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const TO_SECOND_MAIN: Action = advance_to(1, TurnStep::PostcombatMain);

/// Player 0 turns `card` face up.
const fn turn_up(card: &'static str) -> Action {
    Action::TurnFaceUp { player: P0, card }
}

/// Puts `card`'s ability on the stack before the others that wait.
const fn first_on_stack(card: &'static str, ability: u8) -> Action {
    ME.answers(DecisionKind::TriggerOrder, Pick::Trigger { card, ability })
}

const DOWN: &[Permanent] = &[Permanent::new(BOLTBENDER).face_down()];

const CASTS_BENDER: Action = ME.casts_face(BOLTBENDER, FaceIx::DOWN_WARD);
const OPPONENTS_TURN: Action = advance_to(2, TurnStep::PrecombatMain);

/// Boltbender to cast face down, with the mana to turn it up in the opponent's turn. No oracle
/// sets up a permanent that is face down already.
const BENDING: Scenario = Scenario::new("bending")
    .battlefield(P0, &[MOUNTAIN; 5])
    .hand(P0, &[BOLTBENDER]);

const NEW_TARGETS: &[Scenario] = &[
    BENDING
        .titled("Boltbender sends a spell and an ability back at the opponent")
        .interaction(&[BOLT, SORCERER])
        .battlefield(P1, &[SORCERER, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            CASTS_BENDER,
            Resolve,
            OPPONENTS_TURN,
            THEM.activates(SORCERER, 0),
            THEM.targets_player(ME),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            turn_up(BOLTBENDER),
            stack(3),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.picks_up_to(SORCERER),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.life(20),
            THEM.life(16),
        ]),
    BENDING
        .titled("Boltbender changes one of two and leaves the other")
        .interaction(&[BOLT, SORCERER])
        .battlefield(P1, &[SORCERER, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            CASTS_BENDER,
            Resolve,
            OPPONENTS_TURN,
            THEM.activates(SORCERER, 0),
            THEM.targets_player(ME),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            turn_up(BOLTBENDER),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.done_picking(),
            ME.targets(SORCERER),
            Resolve,
            THEM.has(Zone::Graveyard, SORCERER, 1),
            Resolve,
            ME.life(19),
            THEM.life(20),
        ]),
    BENDING
        .titled("Boltbender's controller may change nothing")
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            CASTS_BENDER,
            Resolve,
            OPPONENTS_TURN,
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            turn_up(BOLTBENDER),
            Resolve,
            ME.done_picking(),
            Resolve,
            ME.life(17),
        ]),
    // "If you choose new targets for a spell or ability, those new targets must be legal." Divination
    // has none to change.
    BENDING
        .titled("Boltbender asks nothing about a spell whose targets can't change")
        .interaction(&[DIVINATION, BOLT])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[DIVINATION, BOLT])
        .actions(&[
            CASTS_BENDER,
            Resolve,
            OPPONENTS_TURN,
            THEM.casts(DIVINATION),
            THEM.passes(),
            turn_up(BOLTBENDER),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            // Lightning Bolt, the turn's draw and two more.
            THEM.has_cards(Zone::Hand, 4),
        ]),
    // The new targets are legal for the spell of its controller, who is still the opponent.
    POD.titled("Boltbender moves a spell from one opponent at the other")
        .interaction(&[BOLT, ADELINE, URZA, REKI])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, DOWN)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            turn_up(BOLTBENDER),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.life(40),
            Player(P2).life(37),
        ]),
];

const TURNED_UP: &[Scenario] = &[
    Scenario::new("Kaust turns up an attacker, whose combat damage draws a card")
        .interaction(&[INTERCEPTOR])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[KAUST, BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[INTERCEPTOR])
        .library(P0, &[FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INTERCEPTOR),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.activates(KAUST, 1),
            Resolve,
            ME.face_down(INTERCEPTOR, 0),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(15),
            // One card of the turn's draw, and one for the Interceptor. The Bears were never
            // face down.
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Kaust draws nothing for a creature that turned face up the turn before")
        .interaction(&[INTERCEPTOR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KAUST, ISLAND, ISLAND, ISLAND, ISLAND])
        .permanents(P0, &[Permanent::new(INTERCEPTOR).face_down()])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            turn_up(INTERCEPTOR),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 1),
            ME.passes(),
            ME.attacks_with(INTERCEPTOR),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 1),
        ]),
    // CR 701.40g: it is revealed and stays face down, so it never turned face up.
    Scenario::new("A manifested instant that Kaust reveals was not turned face up")
        .battlefield(P0, &[KAUST])
        .permanents(P0, &[Permanent::new(INSTANT).manifested()])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(INSTANT),
            ME.done_attacking(),
            ME.activates(KAUST, 1),
            Resolve,
            ME.face_down(INSTANT, 1),
            TO_SECOND_MAIN,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // CR 707.2: whether it was turned face up is no copiable value.
    Scenario::new("A copy of a creature that was turned face up was not turned up itself")
        .interaction(&[INTERCEPTOR, POLYMORPH])
        .battlefield(
            P0,
            &[
                KAUST, SAMBAR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ISLAND, ISLAND,
            ],
        )
        .permanents(P0, &[Permanent::new(INTERCEPTOR).face_down()])
        .hand(P0, &[POLYMORPH])
        .library(P0, &[FOREST, FOREST, FOREST])
        .actions(&[
            turn_up(INTERCEPTOR),
            ME.casts(POLYMORPH),
            ME.targets(SAMBAR),
            ME.targets(INTERCEPTOR),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(INTERCEPTOR),
            ME.attacks_with(INTERCEPTOR),
            ME.done_attacking(),
            TO_SECOND_MAIN,
            // The Sambar is a 3/1 now, and the Interceptor has its megamorph counter.
            THEM.life(13),
            ME.has_cards(Zone::Hand, 1),
        ]),
    POD.titled("Kaust draws for each creature that hits, whichever opponent it hits")
        .interaction(&[INTERCEPTOR, BOLTBENDER, ADELINE, URZA, REKI])
        .battlefield(
            P0,
            &[KAUST, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN],
        )
        .permanents(
            P0,
            &[
                Permanent::new(INTERCEPTOR).face_down(),
                Permanent::new(BOLTBENDER).face_down(),
            ],
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .actions(&[
            turn_up(INTERCEPTOR),
            turn_up(BOLTBENDER),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(INTERCEPTOR),
            attacks(ME, Player(P1)),
            ME.attacks_with(BOLTBENDER),
            attacks(ME, Player(P2)),
            ME.done_attacking(),
            first_on_stack(KAUST, 0),
            Resolve,
            Resolve,
            Player(P2).life(36),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

const ONCE_MORE: &[Scenario] = &[
    // Boltbender and Secret Plans trigger at once, each twice. The second time, Boltbender's
    // ability changes what the first changed.
    BENDING
        .titled("Panoptic Projektor has two abilities each trigger twice")
        .interaction(&[BOLTBENDER, PLANS, BOLT])
        .battlefield(
            P0,
            &[
                PROJEKTOR, PLANS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            CASTS_BENDER,
            Resolve,
            OPPONENTS_TURN,
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            turn_up(BOLTBENDER),
            first_on_stack(PLANS, 1),
            first_on_stack(PLANS, 1),
            stack(5),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Two Panoptic Projektors have an ability trigger three times")
        .interaction(&[INTERCEPTOR, PLANS])
        .battlefield(
            P0,
            &[
                PROJEKTOR, PROJEKTOR, PLANS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[INTERCEPTOR])
        .library(P0, &[FOREST; 4])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("An opponent's Panoptic Projektor adds no trigger of yours")
        .interaction(&[INTERCEPTOR, PLANS])
        .battlefield(
            P0,
            &[
                PLANS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &[PROJEKTOR])
        .hand(P0, &[INTERCEPTOR])
        .library(P0, &[FOREST; 4])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Panoptic Projektor adds no trigger to an ability with another cause")
        .interaction(&[MASTERY])
        .battlefield(P0, &[PROJEKTOR, MASTERY])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[SAMBAR, FOREST, FOREST])
        .actions(&[
            ME.casts(ORNITHOPTER),
            stack(2),
            Resolve,
            ME.face_down(SAMBAR, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Panoptic Projektor makes only the next face-down creature spell cost less")
        .interaction(&[BOLTBENDER, INTERCEPTOR, DIVINATION])
        .battlefield(
            P0,
            &[
                PROJEKTOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[BOLTBENDER, INTERCEPTOR, SAMBAR, DIVINATION])
        .library(P0, &[FOREST; 4])
        .actions(&[
            ME.activates(PROJEKTOR, 0),
            Resolve,
            // A noncreature spell and a face-up creature spell leave it for a later spell.
            ME.casts(DIVINATION),
            Resolve,
            ME.tapped(ISLAND, 3),
            ME.casts(SAMBAR),
            Resolve,
            ME.tapped(ISLAND, 5),
            ME.casts_face(BOLTBENDER, FaceIx::DOWN_WARD),
            ME.tapped(ISLAND, 5),
            Resolve,
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            ME.tapped(ISLAND, 8),
        ]),
];

const COLORLESS_AND_POWERFUL: &[Scenario] = &[
    Scenario::new("Ugin's Mastery manifests for a face-down spell, which is colorless")
        .interaction(&[INTERCEPTOR])
        .battlefield(P0, &[MASTERY, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[INTERCEPTOR])
        .library(P0, &[SAMBAR, FOREST])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            stack(2),
            Resolve,
            ME.face_down(SAMBAR, 1),
            Resolve,
            ME.face_down(INTERCEPTOR, 1),
        ]),
    Scenario::new("Ugin's Mastery turns a face-down creature up after an attack with power 6")
        .battlefield(P0, &[MASTERY, WATCHWOLF, WATCHWOLF])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[SAMBAR, FOREST])
        .actions(&[
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.face_down(SAMBAR, 1),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            ME.attacks_with(WATCHWOLF),
            ME.yes(),
            ME.face_down(SAMBAR, 0),
        ]),
    Scenario::new("Ugin's Mastery needs attackers with total power 6")
        .battlefield(P0, &[MASTERY, WATCHWOLF])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[SAMBAR, FOREST])
        .actions(&[
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.face_down(SAMBAR, 1),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            // Nothing else can attack, and nothing triggered.
            ME.face_down(SAMBAR, 1),
        ]),
];

const VEILED: &[Scenario] = &[
    Scenario::new("Veiled Ascension gives flying counters to creatures there and arriving")
        .interaction(&[INTERCEPTOR])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, BEARS,
            ],
        )
        .permanents(P0, &[Permanent::new(SAMBAR).manifested()])
        .permanents(P1, &[Permanent::new(WATCHWOLF).manifested()])
        .hand(P0, &[ASCENSION, INTERCEPTOR, ORNITHOPTER])
        .actions(&[
            ME.casts(ASCENSION),
            Resolve,
            Resolve,
            ME.counters(SAMBAR, CounterKind::Flying, 1),
            ME.counters(BEARS, CounterKind::Flying, 0),
            THEM.counters(WATCHWOLF, CounterKind::Flying, 0),
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            ME.counters(INTERCEPTOR, CounterKind::Flying, 1),
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.counters(ORNITHOPTER, CounterKind::Flying, 0),
        ]),
    Scenario::new("Veiled Ascension's cloaked card enters with a flying counter")
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[ASCENSION])
        .library(P0, &[SAMBAR, FOREST])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.face_down(SAMBAR, 1),
            ME.counters(SAMBAR, CounterKind::Flying, 1),
        ]),
    Scenario::new("Veiled Ascension's controller may cloak nothing")
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[ASCENSION])
        .library(P0, &[SAMBAR, FOREST])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.controls(SAMBAR, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, for [`super::MODULES`].
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BOLTBENDER, NEW_TARGETS),
    (KAUST, TURNED_UP),
    (PROJEKTOR, ONCE_MORE),
    (MASTERY, COLORLESS_AND_POWERFUL),
    (ASCENSION, VEILED),
];
