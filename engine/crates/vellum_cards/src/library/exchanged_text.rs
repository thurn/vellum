//! Creatures that exchanged their text boxes (Exchange of Words). Each has the abilities of the
//! other's rules text and still its own name, types, power and toughness ([CR 612.5]): "This
//! replaces all of the rules text of each object with the rules text of the other object."
//!
//! [CR 612.5]: https://yawgatog.com/resources/magic-rules/#R6125

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const WORDS: &str = names::EXCHANGE_OF_WORDS;
const TIM: &str = names::PRODIGAL_SORCERER;
const MARO: &str = names::MARO;
const KING: &str = names::GOBLIN_KING;
const TRAVELER: &str = names::DOOMED_TRAVELER;
const CLONE: &str = names::CLONE;
const BOREAL: &str = names::BOREAL_ELEMENTAL;
const FROG: &str = names::TURN_TO_FROG;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const REMOVAL: &str = props::REMOVAL.card;
const SPIRIT: &str = "Spirit Token";

const MAIN: TurnStep = TurnStep::PrecombatMain;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const SAGE: &str = names::SOMBERWALD_SAGE;
const SAVANT: &str = names::BEASTCALLER_SAVANT;
const GEMRAZER: &str = names::GEMRAZER;
const RAIDERS: &str = names::MONSS_GOBLIN_RAIDERS;

/// Player 0 has a Grizzly Bears and the mana for Exchange of Words with four lands left over.
/// Player 1's battlefield is each scenario's own.
const WRITES: Scenario = Scenario::new("writes")
    .battlefield(
        P0,
        &[
            BEAR, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .hand(P0, &[WORDS])
    .library(P0, &[names::ISLAND; 4])
    .library(P1, &[names::ISLAND; 4]);

const EXCHANGED: &[Scenario] = &[
    WRITES
        .titled("An exchanged activated ability is used by the creature that has it now")
        .interaction(&[TIM])
        .battlefield(P1, &[TIM])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.pt(BEAR, 2, 2),
            THEM.pt(TIM, 1, 1),
            ME.activates_merged(BEAR, 0, 0),
            ME.targets(TIM),
            Resolve,
            THEM.has(Zone::Graveyard, TIM, 1),
        ]),
    WRITES
        .titled("Exchanged texts go back when Exchange of Words leaves")
        .interaction(&[TIM])
        .battlefield(P1, &[TIM, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[REMOVAL])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.can_activate(BEAR, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, MAIN),
            THEM.can_activate(TIM, false),
            THEM.casts(REMOVAL),
            THEM.targets(WORDS),
            Resolve,
            THEM.can_activate(TIM, true),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, MAIN),
            ME.can_activate(BEAR, false),
        ]),
    WRITES
        .titled(
            "An exchanged power and toughness ability sets the size of the creature that has it",
        )
        .interaction(&[MARO])
        .battlefield(P1, &[MARO])
        .hand(P1, &[names::ISLAND; 4])
        .hand(P0, &[WORDS, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            THEM.pt(MARO, 4, 4),
            Resolve,
            // Its star is 0 with no ability to define it, so Maro dies. The Bears keep its text.
            THEM.has(Zone::Graveyard, MARO, 1),
            ME.pt(BEAR, 3, 3),
        ]),
    WRITES
        .titled("An exchanged static ability affects the board from its new creature")
        .interaction(&[KING, names::MONSS_GOBLIN_RAIDERS])
        .battlefield(
            P0,
            &[BEAR, names::MONSS_GOBLIN_RAIDERS, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[KING])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            ME.targets(KING),
            ME.pt(names::MONSS_GOBLIN_RAIDERS, 2, 2),
            Resolve,
            // Goblin King is a Goblin other than the creature that has the text now.
            THEM.pt(KING, 3, 3),
            ME.pt(names::MONSS_GOBLIN_RAIDERS, 2, 2),
            ME.pt(BEAR, 2, 2),
        ]),
    WRITES
        .titled("An exchanged dies trigger sees its new creature die, and not the old one")
        .interaction(&[TRAVELER, BOLT])
        .battlefield(P1, &[TRAVELER])
        .hand(P0, &[WORDS, BOLT, BOLT])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.casts(BOLT),
            ME.targets(TRAVELER),
            Resolve,
            THEM.has(Zone::Graveyard, TRAVELER, 1),
            THEM.controls(SPIRIT, 0),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            Resolve,
            ME.controls(SPIRIT, 1),
        ]),
    // Boreal Elemental's text makes spells its controller's opponents cast that target it cost {2}
    // more. Player 1 has one Mountain, so Lightning Bolt can target anything but the Bears.
    WRITES
        .titled("An exchanged tax on targeting is counted before a target is offered")
        .interaction(&[BOREAL, BOLT])
        .battlefield(P1, &[BOREAL, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.deciding(DecisionKind::Target, 3),
            THEM.targets(BOREAL),
            THEM.controls(BOREAL, 1),
        ]),
    WRITES
        .titled("A copy of a creature with exchanged text has the text printed on it")
        .interaction(&[TIM, CLONE])
        .battlefield(P1, &[TIM])
        .hand(P0, &[WORDS, CLONE])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(TIM),
            ME.controls(TIM, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.done_attacking(),
            advance_to(3, MAIN),
            ME.can_activate(TIM, true),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, MAIN),
            THEM.can_activate(TIM, false),
        ]),
    WRITES
        .titled("An effect that removes all abilities removes exchanged text")
        .interaction(&[TIM, FROG])
        .battlefield(P1, &[TIM])
        .hand(P0, &[WORDS, FROG])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.can_activate(BEAR, true),
            ME.casts(FROG),
            ME.targets(BEAR),
            Resolve,
            ME.can_activate(BEAR, false),
            ME.pt(BEAR, 1, 1),
        ]),
    WRITES
        .titled("A second exchange moves the text a creature has now")
        .interaction(&[TIM])
        .battlefield(
            P0,
            &[
                BEAR, ELK, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[TIM])
        .hand(P0, &[WORDS, WORDS])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            ME.targets(TIM),
            Resolve,
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            ME.targets(ELK),
            Resolve,
            ME.can_activate(BEAR, false),
            ME.can_activate(ELK, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, MAIN),
            THEM.can_activate(TIM, false),
        ]),
    WRITES
        .titled("Two opponents' creatures exchange text in a game of three")
        .interaction(&[TIM])
        .seats(3)
        .battlefield(P1, &[TIM])
        .battlefield(P2, &[ELK])
        .library(P2, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(ELK),
            ME.targets(TIM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            Player(P2).passes(),
            ME.done_attacking(),
            advance_to(2, MAIN),
            THEM.can_activate(TIM, false),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            Player(P2).passes(),
            THEM.done_attacking(),
            advance_to(3, MAIN),
            Player(P2).can_activate(ELK, true),
        ]),
    Scenario::new("Restricted mana from exchanged text casts a creature spell")
        .interaction(&[SAGE, TIM])
        .battlefield(P0, &[BEAR, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SAGE])
        .hand(P0, &[WORDS, TIM])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.casts(TIM),
            ME.tapped(BEAR, 1),
            Resolve,
            ME.controls(TIM, 1),
        ]),
    Scenario::new("Restricted mana from exchanged text cannot cast a noncreature spell")
        .interaction(&[SAGE, BOLT])
        .battlefield(P0, &[BEAR, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SAGE])
        .hand(P0, &[WORDS, BOLT])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(WORDS),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: BOLT,
                available: false,
            }),
        ]),
    Scenario::new("Restricted mana from a card under a mutated permanent casts a creature spell")
        .interaction(&[SAVANT, GEMRAZER, RAIDERS])
        .battlefield(P0, &[SAVANT, FOREST, FOREST, FOREST])
        .hand(P0, &[GEMRAZER, RAIDERS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            Action::Cast {
                player: P0,
                card: GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.controls(GEMRAZER, 1),
            ME.casts(RAIDERS),
            ME.tapped(GEMRAZER, 1),
            Resolve,
            ME.controls(RAIDERS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WORDS, EXCHANGED)];
