//! Static abilities that depend on a life total or on what an Equipment is attached to, and what
//! activating an ability reads of its payment: a trigger on spending some amount of mana
//! ([`vellum_card::ManaEvent::ActivatesSpending`]) and abilities lent with a color of mana that pays
//! for them ([`vellum_card::Lends::ActivatedColorAsAny`]).

use vellum_card::{CounterKind, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{GameFormat, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack, wins};

use crate::names;

const BANE: &str = names::BANE_LORD_OF_DARKNESS;
const BHAAL: &str = names::BHAAL_LORD_OF_MURDER;
const DYNAHEIR: &str = names::DYNAHEIR_INVOKER_ADEPT;
const GRELL: &str = names::GRELL_PHILOSOPHER;
const LAEZEL: &str = names::LAEZEL_VLAAKITHS_CHAMPION;
const MYRKUL: &str = names::MYRKUL_LORD_OF_BONES;
const PACT: &str = names::PACT_WEAPON;
const RAGGADRAGGA: &str = names::RAGGADRAGGA_GOREGUTS_BOSS;

const AIR_ELEMENTAL: &str = names::AIR_ELEMENTAL;
const BATTLEGROWTH: &str = names::BATTLEGROWTH;
const BEARS: &str = names::GRIZZLY_BEARS;
const CLONE: &str = names::CLONE;
const EARTHQUAKE: &str = names::EARTHQUAKE;
/// "{4}, {T}: Put a -1/-1 counter on target creature."
const EFFIGY: &str = names::GNARLED_EFFIGY;
/// "{X}{R}, {T}, Sacrifice this creature: It deals X damage to any target."
const CINDERS: &str = names::CINDER_ELEMENTAL;
const ELVES: &str = names::LLANOWAR_ELVES;
const GROWTH: &str = names::GIANT_GROWTH;
/// "{B}, Sacrifice this creature: Target opponent discards a card at random."
const MINDSUCKER: &str = names::URBORG_MINDSUCKER;
const MURDER: &str = names::MURDER;
/// "{1}{R}, Sacrifice this creature: It deals 3 damage to target player or planeswalker."
const REPLICA: &str = names::VULSHOK_REPLICA;
/// "{3}, {T}: This artifact deals 1 damage to any target."
const ROD: &str = names::ROD_OF_RUIN;
const SORCERER: &str = names::PRODIGAL_SORCERER;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// Murder cast at Bane, whose controller has `life`.
const fn murdered(title: &'static str, life: i16) -> Scenario {
    Scenario::new(title)
        .interaction(&[MURDER])
        .life(P0, life)
        .battlefield(P0, &[BANE])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .at(2, P1, TurnStep::PrecombatMain)
}

/// Grizzly Bears die beside Bane, with a 2/2 and a 4/4 in hand.
const fn bears_die(title: &'static str) -> Scenario {
    Scenario::new(title)
        .interaction(&[MURDER, GROWTH, ELVES])
        .battlefield(P0, &[BANE, BEARS, SWAMP, SWAMP, SWAMP, FOREST])
        .hand(P0, &[MURDER, GROWTH, ELVES, AIR_ELEMENTAL])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
}

const BANE_SCENARIOS: &[Scenario] = &[
    murdered(
        "Bane is indestructible at exactly half its controller's starting life",
        10,
    )
    .actions(&[THEM.casts(MURDER), Resolve, ME.controls(BANE, 1)]),
    murdered("Bane can be destroyed one life above half", 11).actions(&[
        THEM.casts(MURDER),
        Resolve,
        ME.controls(BANE, 0),
    ]),
    murdered("Bane reads half of a Commander game's 40 life", 20)
        .format(GameFormat::Commander)
        .command_zone(P0, &[BANE])
        .command_zone(P1, &[BANE])
        .life(P0, 20)
        .actions(&[THEM.casts(MURDER), Resolve, ME.controls(BANE, 1)]),
    // Bane and its controller are dealt 2 damage together, and only then is it asked whether Bane
    // has lethal damage.
    Scenario::new("Bane survives the damage that brings its controller to half their life")
        .interaction(&[EARTHQUAKE])
        .life(P0, 12)
        .battlefield(P0, &[BANE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[EARTHQUAKE])
        .actions(&[
            ME.casts(EARTHQUAKE),
            ME.x(2),
            Resolve,
            ME.life(10),
            ME.controls(BANE, 1),
        ]),
    bears_die("Bane's controller draws the card that the opponent gives").actions(&[
        ME.casts(MURDER),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        THEM.yes(),
        ME.has(Zone::Hand, SWAMP, 1),
        ME.has(Zone::Hand, ELVES, 1),
        ME.has(Zone::Hand, AIR_ELEMENTAL, 1),
    ]),
    // Of the 1/1 and the 4/4 only the 1/1 is offered.
    bears_die("Bane offers no creature card tougher than the one that died").actions(&[
        ME.casts(MURDER),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        THEM.no(),
        ME.picks_up_to(ELVES),
        ME.controls(ELVES, 1),
        ME.has(Zone::Hand, AIR_ELEMENTAL, 1),
    ]),
    bears_die("Bane reads the toughness the dead creature last had").actions(&[
        ME.casts(GROWTH),
        ME.targets(BEARS),
        Resolve,
        ME.casts(MURDER),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        THEM.no(),
        ME.picks_up_to(AIR_ELEMENTAL),
        ME.controls(AIR_ELEMENTAL, 1),
    ]),
];

const BHAAL_SCENARIOS: &[Scenario] = &[
    // A goaded creature attacks if able (CR 701.15b).
    Scenario::new("Bhaal's counter goes on a creature that then has to attack")
        .interaction(&[MURDER])
        .battlefield(P0, &[BHAAL, BEARS, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[MURDER])
        .library(P1, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.targets(AIR_ELEMENTAL),
            Resolve,
            THEM.counters(AIR_ELEMENTAL, CounterKind::PlusOne, 1),
            THEM.pt(AIR_ELEMENTAL, 5, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.tapped(AIR_ELEMENTAL, 1),
            ME.life(15),
        ]),
];

const MYRKUL_SCENARIOS: &[Scenario] = &[
    Scenario::new("Myrkul's token is an enchantment and no creature")
        .interaction(&[MURDER])
        .battlefield(P0, &[MYRKUL, BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, BEARS, 1),
            ME.controls(BEARS, 1),
            ME.creature(BEARS, false),
        ]),
    // Earthquake destroys both Bears. The card in exile is Clone, whatever the permanent was a copy
    // of. The token may enter as a copy of a creature, and its controller declines.
    Scenario::new("Myrkul copies the card of a Clone and not what it was a copy of")
        .interaction(&[EARTHQUAKE, CLONE])
        .battlefield(
            P0,
            &[
                MYRKUL, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[EARTHQUAKE, CLONE])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 1),
            ME.casts(EARTHQUAKE),
            ME.x(2),
            Resolve,
            Resolve,
            ME.yes(),
            ME.done_picking(),
            ME.has(Zone::Exile, CLONE, 1),
            ME.controls(BEARS, 0),
            ME.controls(CLONE, 1),
            ME.creature(CLONE, false),
        ]),
];

/// Pact Weapon is attached to Grizzly Bears, which attack and reveal a card of mana value 5 from the
/// top of the library.
const fn pact(title: &'static str) -> Scenario {
    Scenario::new(title)
        .interaction(&[MURDER])
        .life(P0, 3)
        .battlefield(P0, &[PACT, BEARS, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[FOREST, MURDER])
        .library(P0, &[AIR_ELEMENTAL, SWAMP, SWAMP])
}

const PACT_SCENARIOS: &[Scenario] = &[pact(
    "Pact Weapon keeps its controller in the game at 0 or less life until it is unattached",
)
.actions(&[
    ME.activates(PACT, 2),
    ME.picks(FOREST),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    Resolve,
    ME.has(Zone::Hand, AIR_ELEMENTAL, 1),
    ME.pt(BEARS, 7, 7),
    ME.life(-2),
    // The one creature is its target, and nobody can respond.
    ME.casts(MURDER),
    wins(THEM),
])];

const RAGGADRAGGA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Raggadragga's creature with a mana ability is larger and untaps as it attacks")
        .interaction(&[ELVES])
        .battlefield(P0, &[RAGGADRAGGA, ELVES, BEARS])
        .actions(&[
            ME.pt(ELVES, 3, 3),
            ME.pt(BEARS, 2, 2),
            ME.pt(RAGGADRAGGA, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(1),
            ME.tapped(ELVES, 1),
            Resolve,
            ME.tapped(ELVES, 0),
            ME.tapped(BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("Raggadragga enlarges a creature that copies one with a mana ability")
        .interaction(&[CLONE, ELVES])
        .battlefield(P0, &[RAGGADRAGGA, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELVES])
        .hand(P0, &[CLONE])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(ELVES),
            ME.pt(ELVES, 3, 3),
            THEM.pt(ELVES, 1, 1),
        ]),
    // {X}{R} with X = 6 is seven mana, and with X = 5 six.
    Scenario::new("Raggadragga reads the seven mana spent on a spell with X")
        .interaction(&[EARTHQUAKE])
        .battlefield(
            P0,
            &[
                RAGGADRAGGA,
                AIR_ELEMENTAL,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[EARTHQUAKE])
        .actions(&[
            ME.casts(EARTHQUAKE),
            ME.x(6),
            ME.targets(AIR_ELEMENTAL),
            stack(2),
            Resolve,
            ME.pt(AIR_ELEMENTAL, 11, 11),
        ]),
    Scenario::new("Raggadragga ignores a spell that six mana was spent on")
        .interaction(&[EARTHQUAKE])
        .battlefield(
            P0,
            &[
                RAGGADRAGGA,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[EARTHQUAKE])
        .actions(&[ME.casts(EARTHQUAKE), ME.x(5), ME.life(15)]),
];

const GRELL_SCENARIOS: &[Scenario] = &[
    // {1}{R} is paid with two Islands, by the Horror that arrives and by one already there.
    Scenario::new("Grell Philosopher lends an artifact's ability to each Horror for blue mana")
        .interaction(&[MINDSUCKER, REPLICA])
        .battlefield(
            P0,
            &[
                MINDSUCKER, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &[REPLICA])
        .hand(P0, &[GRELL])
        .actions(&[
            ME.can_activate(MINDSUCKER, false),
            ME.casts(GRELL),
            Resolve,
            Resolve,
            ME.can_activate(BEARS, false),
            ME.activates_lent(GRELL, 1, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Graveyard, GRELL, 1),
            // The Horror keeps the ability though the Philosopher has left.
            ME.activates_lent(MINDSUCKER, 0, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            THEM.controls(REPLICA, 1),
        ]),
    Scenario::new("Grell Philosopher lends again in its controller's upkeep")
        .interaction(&[REPLICA])
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[GRELL, ISLAND, ISLAND])
        .battlefield(P1, &[REPLICA])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(GRELL, true),
        ]),
];

const LAEZEL_SCENARIOS: &[Scenario] = &[
    Scenario::new("Lae'zel adds one counter to those its controller puts on their creature")
        .interaction(&[BATTLEGROWTH])
        .battlefield(P0, &[LAEZEL, BEARS, FOREST, FOREST])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[BATTLEGROWTH, BATTLEGROWTH])
        .actions(&[
            ME.casts(BATTLEGROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            ME.casts(BATTLEGROWTH),
            ME.targets(AIR_ELEMENTAL),
            Resolve,
            THEM.counters(AIR_ELEMENTAL, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Lae'zel ignores a counter that an opponent puts on her controller's creature")
        .interaction(&[BATTLEGROWTH])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[LAEZEL])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[BATTLEGROWTH])
        .actions(&[
            THEM.casts(BATTLEGROWTH),
            Resolve,
            ME.counters(LAEZEL, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Lae'zel adds one energy counter to those her controller gets")
        .interaction(&[names::ATTUNE_WITH_AETHER])
        .battlefield(P0, &[LAEZEL, FOREST])
        .hand(P0, &[names::ATTUNE_WITH_AETHER])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.casts(names::ATTUNE_WITH_AETHER),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.player_counters(CounterKind::Energy, 3),
        ]),
    Scenario::new(
        "Lae'zel adds one loyalty as a planeswalker enters and as its ability is paid for",
    )
    .interaction(&[names::JACE_BELEREN])
    .battlefield(P0, &[LAEZEL, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[names::JACE_BELEREN])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(names::JACE_BELEREN),
        Resolve,
        ME.has_loyalty(names::JACE_BELEREN, 4),
        // "+2: Each player draws a card."
        ME.activates(names::JACE_BELEREN, 0),
        ME.has_loyalty(names::JACE_BELEREN, 7),
    ]),
];

/// Dynaheir, whose delayed ability waits, beside an Air Elemental of the other player.
const fn dynaheir(title: &'static str, mine: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, mine)
        .battlefield(P1, &[AIR_ELEMENTAL])
}

const DYNAHEIR_SCENARIOS: &[Scenario] = &[
    dynaheir(
        "Dynaheir copies the next ability that four mana was spent on, and no later one",
        &[
            DYNAHEIR, EFFIGY, EFFIGY, ROD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .interaction(&[EFFIGY, ROD])
    .actions(&[
        ME.activates(DYNAHEIR, 1),
        Resolve,
        // {3} is too little, and the delayed ability still waits.
        ME.activates(ROD, 0),
        ME.targets_player(THEM),
        stack(1),
        Resolve,
        THEM.life(19),
        ME.activates(EFFIGY, 0),
        ME.targets(AIR_ELEMENTAL),
        stack(2),
        Resolve,
        ME.targets(AIR_ELEMENTAL),
        Resolve,
        THEM.counters(AIR_ELEMENTAL, CounterKind::MinusOne, 1),
        Resolve,
        THEM.counters(AIR_ELEMENTAL, CounterKind::MinusOne, 2),
        ME.activates(EFFIGY, 0),
        ME.targets(AIR_ELEMENTAL),
        // Nobody can respond, so it resolves at once, alone.
        THEM.counters(AIR_ELEMENTAL, CounterKind::MinusOne, 3),
    ]),
    // {X}{R} with X = 3.
    dynaheir(
        "Dynaheir counts the mana spent on an ability's X",
        &[DYNAHEIR, CINDERS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .interaction(&[CINDERS])
    .actions(&[
        ME.activates(DYNAHEIR, 1),
        Resolve,
        ME.activates(CINDERS, 0),
        ME.x(3),
        ME.targets_player(THEM),
        stack(2),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        THEM.life(17),
        Resolve,
        THEM.life(14),
    ]),
    dynaheir(
        "Dynaheir's delayed ability ends with the turn",
        &[DYNAHEIR, EFFIGY, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .interaction(&[EFFIGY])
    .library(P0, &[SWAMP, SWAMP, SWAMP])
    .library(P1, &[SWAMP, SWAMP, SWAMP])
    .actions(&[
        ME.activates(DYNAHEIR, 1),
        Resolve,
        advance_to(2, TurnStep::Upkeep),
        THEM.passes(),
        ME.activates(EFFIGY, 0),
        ME.targets(AIR_ELEMENTAL),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.counters(AIR_ELEMENTAL, CounterKind::MinusOne, 1),
    ]),
    dynaheir(
        "Dynaheir lets a creature that just arrived use its {T} ability",
        &[DYNAHEIR, ISLAND, ISLAND, ISLAND],
    )
    .interaction(&[SORCERER])
    .hand(P0, &[SORCERER])
    .actions(&[
        ME.casts(SORCERER),
        Resolve,
        ME.activates(SORCERER, 0),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(19),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        // Dynaheir alone may attack: the Sorcerer has no haste.
        ME.deciding(DecisionKind::Attacker, 2),
    ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BANE, BANE_SCENARIOS),
    (BHAAL, BHAAL_SCENARIOS),
    (MYRKUL, MYRKUL_SCENARIOS),
    (PACT, PACT_SCENARIOS),
    (RAGGADRAGGA, RAGGADRAGGA_SCENARIOS),
    (GRELL, GRELL_SCENARIOS),
    (LAEZEL, LAEZEL_SCENARIOS),
    (DYNAHEIR, DYNAHEIR_SCENARIOS),
];
