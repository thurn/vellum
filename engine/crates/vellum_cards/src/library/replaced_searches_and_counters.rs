//! Replacements that have a player search only the top cards of a library
//! ([`vellum_card::Rewrite::SearchTop`]), that put counters instead of damage
//! ([`vellum_card::Rewrite::AsCounters`]) and that put fewer counters
//! ([`vellum_card::Rewrite::Minus`]), and what activating the abilities of cards in a graveyard
//! costs ([`vellum_card::AbilitySources::GraveyardMatching`]).

use vellum_engine::state::CounterKind::{MinusOne, PlusOne, Shield};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MINDCENSOR: &str = names::AVEN_MINDCENSOR;
const TUTOR: &str = names::DEMONIC_TUTOR;
const WILDS: &str = names::EVOLVING_WILDS;
const EXTRACTION: &str = names::SURGICAL_EXTRACTION;
const DOOMSDAY: &str = names::DOOMSDAY;
const ARCHIVIST: &str = names::ARCHIVIST_OF_OGHMA;

const MAGE: &str = names::SOUL_SCAR_MAGE;
const SHOCK: &str = names::SHOCK;
const PYROCLASM: &str = names::PYROCLASM;
const FIGHT: &str = names::PREY_UPON;
const FURNACE: &str = names::FURNACE_OF_RATH;

const VIZIER: &str = names::VIZIER_OF_REMEDIES;
const DRUID: &str = names::DEVOTED_DRUID;
const SCAR: &str = names::SCAR;
const BRUTE: &str = names::BRAMBLEBACK_BRUTE;
const MAMBA: &str = names::BLIGHT_MAMBA;
const SAMSON: &str = names::DOC_SAMSON_SUPER_PSYCHIATRIST;

const TOOLS: &str = names::EMBALMERS_TOOLS;
const PRIEST: &str = names::ANOINTER_PRIEST;
const CAT: &str = names::SACRED_CAT;

const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SHIELDED: &str = props::SHIELDED.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
/// The third player.
const OTHER: Player = Player(P2);

/// "If an opponent would search a library, that player searches the top four cards of that library
/// instead."
const SEARCHES: &[Scenario] = &[
    Scenario::new("An opponent of Aven Mindcensor's controller finds the fourth card")
        .interaction(&[TUTOR])
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[TUTOR])
        .library(P0, &[ISLAND, ISLAND, ISLAND, WOLF, BEARS])
        .battlefield(P1, &[MINDCENSOR])
        .actions(&[
            ME.casts(TUTOR),
            Resolve,
            ME.picks(WOLF),
            ME.has(Zone::Hand, WOLF, 1),
            ME.has_cards(Zone::Library, 4),
        ]),
    // The basic land is the fifth card, so the search has nothing to offer and asks nothing.
    Scenario::new("A card below the top four is not found")
        .interaction(&[WILDS])
        .battlefield(P0, &[WILDS])
        .library(P0, &[BEARS, BEARS, BEARS, BEARS, FOREST])
        .battlefield(P1, &[MINDCENSOR])
        .actions(&[
            ME.activates(WILDS, 0),
            Resolve,
            ME.controls(FOREST, 0),
            ME.has_cards(Zone::Library, 5),
            stack(0),
        ]),
    Scenario::new("Aven Mindcensor's controller searches the whole library")
        .interaction(&[WILDS])
        .battlefield(P0, &[WILDS, MINDCENSOR])
        .library(P0, &[BEARS, BEARS, BEARS, BEARS, FOREST])
        .actions(&[
            ME.activates(WILDS, 0),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.controls(FOREST, 1),
        ]),
    Scenario::new("Two Aven Mindcensors leave the same four cards")
        .interaction(&[WILDS])
        .battlefield(P0, &[WILDS])
        .library(P0, &[BEARS, BEARS, BEARS, FOREST, BEARS])
        .battlefield(P1, &[MINDCENSOR, MINDCENSOR])
        .actions(&[
            ME.activates(WILDS, 0),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.controls(FOREST, 1),
        ]),
    // The opponent searches the graveyard, hand and library of Aven Mindcensor's controller. The
    // graveyard is searched whole, and of the library the fifth card stays.
    Scenario::new("Of several zones searched only the library is cut to four cards")
        .interaction(&[EXTRACTION])
        .battlefield(P0, &[MINDCENSOR])
        .graveyard(P0, &[BEARS, BEARS])
        .library(P0, &[ISLAND, BEARS, ISLAND, ISLAND, BEARS])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[EXTRACTION])
        .actions(&[
            THEM.casts(EXTRACTION),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.picks_up_to(BEARS),
            THEM.picks_up_to(BEARS),
            ME.has(Zone::Exile, BEARS, 3),
            ME.has(Zone::Library, BEARS, 1),
        ]),
    Scenario::new("Searching the top four cards is still searching the library")
        .interaction(&[WILDS, ARCHIVIST])
        .battlefield(P0, &[WILDS])
        .library(P0, &[BEARS, BEARS, BEARS, BEARS, FOREST])
        .battlefield(P1, &[MINDCENSOR, ARCHIVIST])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(WILDS, 0),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(21),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    // Four cards of the library and one of the graveyard are five, so all are found, and the
    // fifth card of the library is exiled with the rest.
    Scenario::new("A search of a library and a graveyard finds no card below the top four")
        .interaction(&[DOOMSDAY])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[DOOMSDAY])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND, PLAINS, FOREST, MOUNTAIN, WOLF])
        .battlefield(P1, &[MINDCENSOR])
        .actions(&[
            ME.casts(DOOMSDAY),
            Resolve,
            ME.picks(BEARS),
            ME.picks(ISLAND),
            ME.picks(PLAINS),
            ME.picks(FOREST),
            ME.library_top(&[BEARS, ISLAND, PLAINS, FOREST, MOUNTAIN]),
            ME.has(Zone::Exile, WOLF, 1),
        ]),
];

/// "If a source you control would deal noncombat damage to a creature an opponent controls, put
/// that many -1/-1 counters on that creature instead."
const AS_COUNTERS: &[Scenario] = &[
    Scenario::new("A burn spell puts -1/-1 counters on an opponent's creature")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MAGE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(WOLF),
            Resolve,
            Resolve,
            THEM.counters(WOLF, MinusOne, 2),
            THEM.pt(WOLF, 1, 1),
        ]),
    Scenario::new("Each of an opponent's creatures gets counters, and yours is dealt damage")
        .interaction(&[PYROCLASM])
        .battlefield(P0, &[MAGE, WOLF, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PYROCLASM])
        .battlefield(P1, &[WOLF, BEARS])
        .actions(&[
            ME.casts(PYROCLASM),
            Resolve,
            Resolve,
            ME.counters(WOLF, MinusOne, 0),
            ME.pt(WOLF, 3, 3),
            THEM.counters(WOLF, MinusOne, 2),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("An opponent's source deals damage as usual")
        .interaction(&[PYROCLASM])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, WOLF])
        .hand(P0, &[PYROCLASM])
        .battlefield(P1, &[MAGE, WOLF])
        .actions(&[
            ME.casts(PYROCLASM),
            Resolve,
            ME.counters(WOLF, MinusOne, 0),
            THEM.counters(WOLF, MinusOne, 0),
            THEM.has(Zone::Graveyard, MAGE, 1),
        ]),
    // The Bears' 2 damage becomes counters at the same time as the Watchwolf deals its 3.
    Scenario::new("In a fight the creature that gets counters deals all of its damage")
        .interaction(&[FIGHT])
        .battlefield(P0, &[MAGE, BEARS, FOREST])
        .hand(P0, &[FIGHT])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(FIGHT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.pt(WOLF, 1, 1),
        ]),
    Scenario::new("Combat damage is dealt as damage")
        .battlefield(P0, &[MAGE])
        .battlefield(P1, &[WOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MAGE),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.counters(WOLF, MinusOne, 0),
            ME.has(Zone::Graveyard, MAGE, 1),
        ]),
    doubled("Damage turned into counters first is not doubled").actions(&[
        ME.casts(SHOCK),
        ME.targets(BRUTE),
        Resolve,
        Resolve,
        THEM.picks(MAGE),
        THEM.counters(BRUTE, MinusOne, 2),
    ]),
    doubled("Damage doubled first puts twice as many counters").actions(&[
        ME.casts(SHOCK),
        ME.targets(BRUTE),
        Resolve,
        Resolve,
        THEM.picks(FURNACE),
        THEM.counters(BRUTE, MinusOne, 4),
    ]),
    shielded("Taking the counters keeps a shield counter").actions(&[
        ME.casts(SHOCK),
        ME.targets(WOLF),
        Resolve,
        Resolve,
        THEM.picks(MAGE),
        THEM.counters(WOLF, Shield, 1),
        THEM.counters(WOLF, MinusOne, 2),
    ]),
    shielded("A shield counter that prevents the damage leaves none to put counters for").actions(
        &[
            ME.casts(SHOCK),
            ME.targets(WOLF),
            Resolve,
            Resolve,
            THEM.picks(WOLF),
            THEM.counters(WOLF, Shield, 0),
            THEM.counters(WOLF, MinusOne, 0),
        ],
    ),
    Scenario::new("Vizier of Remedies takes one of the counters put instead of damage")
        .interaction(&[SHOCK, VIZIER])
        .battlefield(P0, &[MAGE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .battlefield(P1, &[WOLF, VIZIER])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(WOLF),
            Resolve,
            Resolve,
            THEM.counters(WOLF, MinusOne, 1),
        ]),
    Scenario::new("Only the creature of an opponent of its controller gets counters")
        .seats(3)
        .interaction(&[PYROCLASM])
        .battlefield(P0, &[MAGE, WOLF, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PYROCLASM])
        .battlefield(P1, &[WOLF])
        .battlefield(P2, &[WOLF])
        .actions(&[
            ME.casts(PYROCLASM),
            Resolve,
            Resolve,
            ME.counters(WOLF, MinusOne, 0),
            THEM.counters(WOLF, MinusOne, 2),
            OTHER.counters(WOLF, MinusOne, 2),
        ]),
];

/// Player 0 has Soul-Scar Mage, Furnace of Rath and Shock against a creature that survives 4 of
/// either.
const fn doubled(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[SHOCK, FURNACE, BRUTE])
        .battlefield(P0, &[MAGE, FURNACE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .battlefield(P1, &[BRUTE])
}

/// A 3/3 with a shield counter, and a creature that has the game keep shield counters.
const SHIELDS: &[Permanent] = &[
    Permanent::new(WOLF).counters(Shield, 1),
    Permanent::new(SHIELDED),
];

/// Player 0 has Soul-Scar Mage and Shock against [`SHIELDS`].
const fn shielded(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[SHOCK])
        .battlefield(P0, &[MAGE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .permanents(P1, SHIELDS)
}

/// "If one or more -1/-1 counters would be put on a creature you control, that many -1/-1 counters
/// minus one are put on it instead."
const FEWER: &[Scenario] = &[
    // The cost is paid though it puts no counter.
    Scenario::new("A cost of one -1/-1 counter is paid with none")
        .interaction(&[DRUID])
        .permanents(
            P0,
            &[Permanent::new(VIZIER), Permanent::new(DRUID).tapped()],
        )
        .actions(&[
            ME.activates(DRUID, 1),
            Resolve,
            ME.tapped(DRUID, 0),
            ME.counters(DRUID, MinusOne, 0),
            ME.pt(DRUID, 0, 2),
        ]),
    Scenario::new("An opponent's creature gets every counter")
        .interaction(&[SCAR])
        .battlefield(P0, &[VIZIER, SWAMP])
        .hand(P0, &[SCAR])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(SCAR),
            ME.targets(WOLF),
            Resolve,
            THEM.counters(WOLF, MinusOne, 1),
        ]),
    Scenario::new("A creature enters with one -1/-1 counter fewer")
        .interaction(&[BRUTE])
        .battlefield(P0, &[VIZIER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BRUTE])
        .actions(&[
            ME.casts(BRUTE),
            Resolve,
            ME.counters(BRUTE, MinusOne, 1),
            ME.pt(BRUTE, 3, 4),
        ]),
    Scenario::new("Two Viziers of Remedies take a counter each")
        .interaction(&[BRUTE])
        .battlefield(P0, &[VIZIER, VIZIER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BRUTE])
        .actions(&[
            ME.casts(BRUTE),
            Resolve,
            ME.counters(BRUTE, MinusOne, 0),
            ME.pt(BRUTE, 4, 5),
        ]),
    Scenario::new("Two creatures with infect that deal damage at once put one counter fewer")
        .interaction(&[MAMBA])
        .battlefield(P0, &[WOLF, VIZIER])
        .battlefield(P1, &[MAMBA, MAMBA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, MAMBA),
            THEM.chooses(DecisionKind::Blocker, MAMBA),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.passes(),
            ME.chooses(DecisionKind::DamageDivision, MAMBA),
            advance_to(1, TurnStep::EndOfCombat),
            ME.counters(WOLF, MinusOne, 1),
        ]),
    // One counter less one is none, and then there is nothing to add to. One and one more, less
    // one, is one. The creature's controller chooses.
    both("A counter taken away first leaves none to add to").actions(&[
        ME.casts(SCAR),
        ME.targets(WOLF),
        Resolve,
        ME.picks(VIZIER),
        ME.counters(WOLF, MinusOne, 0),
    ]),
    both("A counter added first leaves one").actions(&[
        ME.casts(SCAR),
        ME.targets(WOLF),
        Resolve,
        ME.picks(SAMSON),
        ME.counters(WOLF, MinusOne, 1),
    ]),
    Scenario::new("+1/+1 counters are put as usual")
        .interaction(&[names::BATTLEGROWTH])
        .battlefield(P0, &[VIZIER, WOLF, FOREST])
        .hand(P0, &[names::BATTLEGROWTH])
        .actions(&[
            ME.casts(names::BATTLEGROWTH),
            ME.targets(WOLF),
            Resolve,
            ME.counters(WOLF, PlusOne, 1),
        ]),
];

/// A permanent that takes a counter away and one that adds one, which is tapped so that Scar is paid
/// for in one way.
const ADDS_AND_TAKES: &[Permanent] = &[
    Permanent::new(VIZIER),
    Permanent::new(SAMSON).tapped(),
    Permanent::new(WOLF),
    Permanent::new(SWAMP),
];

/// Player 0 controls [`ADDS_AND_TAKES`] and casts Scar on their own creature.
const fn both(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[SCAR, SAMSON])
        .permanents(P0, ADDS_AND_TAKES)
        .hand(P0, &[SCAR])
}

/// "Activated abilities of creature cards in your graveyard cost {1} less to activate." A land in
/// hand has the player get priority where they can activate nothing.
const GRAVEYARD_COSTS: &[Scenario] = &[
    Scenario::new("Embalm costs {1} less")
        .interaction(&[PRIEST])
        .battlefield(P0, &[TOOLS, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[PRIEST])
        .actions(&[
            ME.activates(PRIEST, 1),
            ME.has(Zone::Exile, PRIEST, 1),
            ME.tapped(PLAINS, 3),
            Resolve,
            ME.controls(PRIEST, 1),
        ]),
    Scenario::new("Embalm that costs only colored mana costs no less")
        .interaction(&[CAT])
        .battlefield(P0, &[TOOLS, PLAINS])
        .graveyard(P0, &[CAT])
        .actions(&[
            ME.activates(CAT, 0),
            ME.tapped(PLAINS, 1),
            Resolve,
            ME.controls(CAT, 1),
        ]),
    Scenario::new("Two Embalmer's Tools take off {1} each")
        .interaction(&[PRIEST])
        .battlefield(P0, &[TOOLS, TOOLS, PLAINS, PLAINS])
        .graveyard(P0, &[PRIEST])
        .actions(&[
            ME.activates(PRIEST, 1),
            ME.tapped(PLAINS, 2),
            Resolve,
            ME.controls(PRIEST, 1),
        ]),
    Scenario::new("Embalm costs an opponent as much as ever")
        .interaction(&[PRIEST])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[PRIEST])
        .hand(P0, &[ISLAND])
        .battlefield(P1, &[TOOLS])
        .actions(&[ME.can_activate(PRIEST, false)]),
    // Regenerating costs {1}{G}.
    Scenario::new("The abilities of a creature on the battlefield cost as much as ever")
        .interaction(&[MAMBA])
        .battlefield(P0, &[TOOLS, MAMBA, FOREST])
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(MAMBA, false)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MINDCENSOR, SEARCHES),
    (MAGE, AS_COUNTERS),
    (VIZIER, FEWER),
    (TOOLS, GRAVEYARD_COSTS),
];
