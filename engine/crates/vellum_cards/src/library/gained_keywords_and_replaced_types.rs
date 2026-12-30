//! A copy that gains a keyword the permanent it copies lacks (`Rewrite::EnterAsCopyGaining`, CR
//! 707.9a), a copy that gains an ability changing its own size, one that replaces every type, and a
//! text change to a creature type that the card names (`TextWords::CreatureTypesTo`, CR 612.1).

use vellum_card::{Colors, CounterKind, Subtype, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const NEW_BLOOD: &str = names::NEW_BLOOD;
const DUPLICATE: &str = names::FLESH_DUPLICATE;
const GIGANTOPLASM: &str = names::GIGANTOPLASM;
const DINO_DNA: &str = names::DINO_DNA;
const IMITATOR: &str = names::SUNFRILL_IMITATOR;
const KING: &str = names::GOBLIN_KING;
const INTERLOPER: &str = names::VAMPIRE_INTERLOPER;
const ARISTOCRAT: &str = names::VAMPIRE_ARISTOCRAT;
const CALCIDERM: &str = names::CALCIDERM;
const CHUPACABRA: &str = names::RAVENOUS_CHUPACABRA;
const OVERSEER: &str = names::STEEL_OVERSEER;
const RAPTOR: &str = names::RAPTOR_COMPANION;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const DRESS_DOWN: &str = names::DRESS_DOWN;
const WALL: &str = names::WALL_OF_STONE;
const CLONE: &str = names::CLONE;
const BEARS: &str = names::GRIZZLY_BEARS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const TIME: CounterKind = CounterKind::Time;

/// A Goblin King another player controls, and two Vampires, one of which pays for New Blood.
const STOLEN_KING: Scenario = Scenario::setup()
    .interaction(&[KING, INTERLOPER, ARISTOCRAT])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, INTERLOPER, ARISTOCRAT])
    .hand(P0, &[NEW_BLOOD]);

const NEW_BLOOD_SCENARIOS: &[Scenario] = &[
    STOLEN_KING
        .titled("New Blood makes Goblin King a Vampire that strengthens the other Vampires")
        .battlefield(P1, &[KING])
        .actions(&[
            ME.casts(NEW_BLOOD),
            ME.targets(KING),
            ME.picks(INTERLOPER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.tapped(INTERLOPER, 1),
            ME.controls(KING, 1),
            ME.has_subtype(KING, Subtype::Vampire, true),
            ME.has_subtype(KING, Subtype::Goblin, false),
            ME.pt(KING, 2, 2),
            ME.pt(ARISTOCRAT, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(KING, 1),
            ME.pt(ARISTOCRAT, 3, 3),
        ]),
    STOLEN_KING
        .titled("New Blood changes nothing in a text without the chosen creature type")
        .battlefield(P1, &[KING])
        .actions(&[
            ME.casts(NEW_BLOOD),
            ME.targets(KING),
            ME.picks(INTERLOPER),
            Resolve,
            ME.chooses_named("Vampire"),
            ME.controls(KING, 1),
            ME.has_subtype(KING, Subtype::Vampire, false),
            ME.has_subtype(KING, Subtype::Goblin, true),
            ME.pt(ARISTOCRAT, 2, 2),
        ]),
    STOLEN_KING
        .titled("New Blood takes a creature from the second of two opponents")
        .seats(3)
        .battlefield(P2, &[KING])
        .actions(&[
            ME.casts(NEW_BLOOD),
            ME.targets(KING),
            ME.picks(INTERLOPER),
            Resolve,
            ME.chooses_named("Goblin"),
            Player(P2).controls(KING, 0),
            ME.controls(KING, 1),
            ME.pt(ARISTOCRAT, 3, 3),
        ]),
];

const DUPLICATE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Flesh Duplicate gains vanishing 3 as a copy of a creature without vanishing")
        .interaction(&[WALL])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[WALL])
        .hand(P0, &[DUPLICATE])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(DUPLICATE),
            Resolve,
            ME.picks_up_to(WALL),
            ME.counters(WALL, TIME, 3),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.counters(WALL, TIME, 2),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            ME.counters(WALL, TIME, 1),
            advance_to(7, TurnStep::Upkeep),
            Resolve,
            ME.controls(WALL, 1),
            Resolve,
            ME.controls(WALL, 0),
            ME.has(Zone::Graveyard, DUPLICATE, 1),
            THEM.controls(WALL, 1),
        ]),
    Scenario::new("Flesh Duplicate has only the vanishing of the creature it copies")
        .interaction(&[CALCIDERM])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[CALCIDERM])
        .hand(P0, &[DUPLICATE])
        .actions(&[
            ME.casts(DUPLICATE),
            Resolve,
            ME.picks_up_to(CALCIDERM),
            ME.counters(CALCIDERM, TIME, 4),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.counters(CALCIDERM, TIME, 3),
        ]),
    Scenario::new("A copy of a Flesh Duplicate that became a Bear has its vanishing")
        .interaction(&[CHUPACABRA, CLONE])
        .battlefield(P0, &[ISLAND; 4])
        .permanents(P0, &[Permanent::new(SWAMP), Permanent::new(SWAMP)])
        .battlefield(P1, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DUPLICATE, CHUPACABRA])
        .hand(P1, &[CLONE])
        .actions(&[
            ME.casts(DUPLICATE),
            Resolve,
            ME.picks_up_to(BEARS),
            // Only the opponent's Bears can be destroyed, which leaves the Duplicate to copy.
            ME.casts(CHUPACABRA),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CLONE),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.counters(BEARS, TIME, 3),
        ]),
    Scenario::new("Flesh Duplicate copies the vanishing of another Flesh Duplicate and adds none")
        .interaction(&[CHUPACABRA])
        .battlefield(P0, &[ISLAND; 6])
        .permanents(P0, &[Permanent::new(SWAMP), Permanent::new(SWAMP)])
        .battlefield(P1, &[BEARS, ISLAND, ISLAND])
        .hand(P0, &[DUPLICATE, CHUPACABRA])
        .hand(P1, &[DUPLICATE])
        .actions(&[
            ME.casts(DUPLICATE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.casts(CHUPACABRA),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(DUPLICATE),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.counters(BEARS, TIME, 3),
        ]),
    Scenario::new(
        "Flesh Duplicate enters without time counters while creatures lose all abilities",
    )
    .interaction(&[DRESS_DOWN])
    .battlefield(P0, &[ISLAND; 4])
    .battlefield(P1, &[BEARS])
    .hand(P0, &[DRESS_DOWN, DUPLICATE])
    .actions(&[
        ME.casts(DRESS_DOWN),
        Resolve,
        Resolve,
        ME.casts(DUPLICATE),
        Resolve,
        ME.has(Zone::Graveyard, DUPLICATE, 1),
    ]),
    Scenario::new("Flesh Duplicate that copies nothing dies as a 0/0")
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[DUPLICATE])
        .actions(&[
            ME.casts(DUPLICATE),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, DUPLICATE, 1),
        ]),
];

const GIGANTOPLASM_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("The size that Gigantoplasm's ability sets lasts and is not copied")
            .interaction(&[CHUPACABRA, CLONE])
            .battlefield(P0, &[ISLAND; 11])
            .permanents(P0, &[Permanent::new(SWAMP), Permanent::new(SWAMP)])
            .battlefield(
                P1,
                &[
                    BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .hand(P0, &[GIGANTOPLASM, CHUPACABRA])
            .hand(P1, &[CLONE])
            .actions(&[
                ME.casts(GIGANTOPLASM),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.casts(CHUPACABRA),
                Resolve,
                Resolve,
                ME.activates_granted(BEARS, 0),
                ME.x(5),
                Resolve,
                ME.pt(BEARS, 5, 5),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(BEARS, 5, 5),
                THEM.casts(CLONE),
                Resolve,
                THEM.picks_up_to(BEARS),
                THEM.pt(BEARS, 2, 2),
                THEM.activates_granted(BEARS, 0),
                THEM.x(3),
                Resolve,
                THEM.pt(BEARS, 3, 3),
                ME.pt(BEARS, 5, 5),
            ]),
    ];

const DINO_DNA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Dino DNA's token keeps the abilities of the exiled card and none of its types")
        .interaction(&[OVERSEER])
        .battlefield(P0, &[DINO_DNA, ISLAND, ISLAND, ISLAND, ISLAND])
        .permanents(
            P0,
            &[
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .graveyard(P1, &[OVERSEER])
        .actions(&[
            ME.activates(DINO_DNA, 0),
            Resolve,
            THEM.has(Zone::Exile, OVERSEER, 1),
            ME.activates(DINO_DNA, 1),
            Resolve,
            ME.token_pt(OVERSEER, 6, 6),
            ME.colored(Zone::Battlefield, OVERSEER, Colors::GREEN),
            ME.has_subtype(OVERSEER, Subtype::Dinosaur, true),
            ME.has_subtype(OVERSEER, Subtype::Construct, false),
            THEM.has(Zone::Exile, OVERSEER, 1),
        ]),
    Scenario::new("Dino DNA has nothing to copy when it has exiled no card")
        .battlefield(P0, &[ISLAND; 6])
        .permanents(P0, &[Permanent::new(DINO_DNA).tapped()])
        .exile(P1, &[BEARS])
        // A land to play, so that the player is asked what to do.
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(DINO_DNA, false)]),
];

const IMITATOR_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Sunfrill Imitator keeps its name and its ability as a copy")
            .interaction(&[RAPTOR, DREADMAW])
            .battlefield(P0, &[IMITATOR, RAPTOR, DREADMAW])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(IMITATOR),
                ME.done_attacking(),
                ME.targets(RAPTOR),
                Resolve,
                ME.yes(),
                ME.controls(IMITATOR, 1),
                ME.controls(RAPTOR, 1),
                ME.pt(IMITATOR, 3, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(IMITATOR),
                ME.done_attacking(),
                ME.targets(DREADMAW),
                Resolve,
                ME.yes(),
                ME.controls(IMITATOR, 1),
                ME.pt(IMITATOR, 6, 6),
                advance_to(5, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(IMITATOR),
                ME.done_attacking(),
                ME.targets(RAPTOR),
                Resolve,
                ME.no(),
                ME.pt(IMITATOR, 6, 6),
            ]),
    ];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (NEW_BLOOD, NEW_BLOOD_SCENARIOS),
    (DUPLICATE, DUPLICATE_SCENARIOS),
    (GIGANTOPLASM, GIGANTOPLASM_SCENARIOS),
    (DINO_DNA, DINO_DNA_SCENARIOS),
    (IMITATOR, IMITATOR_SCENARIOS),
];
