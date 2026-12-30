//! Replacements of how a permanent enters that count other creatures, and of the combat damage one creature deals and is dealt
//! ([CR 614](https://yawgatog.com/resources/magic-rules/#R614)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const BANNER: &str = names::BANNER_OF_KINSHIP;
const FOG_BANK: &str = names::FOG_BANK;
const ZEGANA: &str = names::PRIME_SPEAKER_ZEGANA;
const GOBLIN: &str = names::RAGING_GOBLIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;

/// "As this artifact enters, choose a creature type. This artifact enters with a fellowship
/// counter on it for each creature you control of the chosen type."
pub const CHOSEN_TYPE_COUNTERS: &[Scenario] = &[
    Scenario::new("the counters count your creatures of the type just chosen")
        .interaction(&[GOBLIN])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, GOBLIN, GOBLIN, BEARS,
            ],
        )
        .battlefield(P1, &[GOBLIN])
        .hand(P0, &[BANNER])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.counters(BANNER, CounterKind::Fellowship, 2),
            ME.pt(GOBLIN, 3, 3),
            ME.pt(BEARS, 2, 2),
            THEM.pt(GOBLIN, 1, 1),
        ]),
    Scenario::new("a type of which you control no creature gives no counters")
        .interaction(&[GOBLIN])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .battlefield(P1, &[GOBLIN])
        .hand(P0, &[BANNER])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.counters(BANNER, CounterKind::Fellowship, 0),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("a replacement of counters doubles those the count gives")
        .interaction(&[GOBLIN, names::DOUBLING_SEASON])
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                GOBLIN,
                names::DOUBLING_SEASON,
            ],
        )
        .hand(P0, &[BANNER])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.counters(BANNER, CounterKind::Fellowship, 2),
            ME.pt(GOBLIN, 3, 3),
        ]),
];

/// "Prevent all combat damage that would be dealt to and dealt by this creature." The Geist is a
/// 3/1 and the Fog Bank with a counter a 1/3, so each would destroy the other.
pub const NO_COMBAT_DAMAGE: &[Scenario] = &[
    Scenario::new("a blocker that deals and is dealt no combat damage")
        .battlefield(P0, &[FLIER])
        .permanents(
            P1,
            &[Permanent::new(FOG_BANK).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            THEM.chooses(DecisionKind::Blocker, FOG_BANK),
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(FLIER, 1),
            THEM.controls(FOG_BANK, 1),
            THEM.life(20),
        ]),
    Scenario::new("damage that is not combat damage is dealt to it")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[FOG_BANK])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(FOG_BANK),
            Resolve,
            THEM.controls(FOG_BANK, 0),
        ]),
];

/// "Enters with X +1/+1 counters on it, where X is the greatest power among other creatures you
/// control", and "draw cards equal to its power".
pub const GREATEST_POWER_COUNTERS: &[Scenario] = &[
    Scenario::new("the greatest power among your other creatures gives the counters")
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, WOLF, BEARS],
        )
        .battlefield(P1, &[names::GURMAG_ANGLER])
        .interaction(&[names::GURMAG_ANGLER])
        .hand(P0, &[ZEGANA])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            ME.casts(ZEGANA),
            Resolve,
            ME.counters(ZEGANA, CounterKind::PlusOne, 3),
            ME.pt(ZEGANA, 4, 4),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    Scenario::new("with no other creature it enters with no counter")
        .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[ZEGANA])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            ME.casts(ZEGANA),
            Resolve,
            ME.pt(ZEGANA, 1, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const ANAFENZA: &str = names::ANAFENZA_THE_FOREMOST;

/// "If a nontoken creature an opponent owns would die or a creature card not on the battlefield
/// would be put into an opponent's graveyard, exile that card instead." (CR 614.1a, CR 700.4.)
pub const GRAVEYARD_BY_ZONE: &[Scenario] = &[
    Scenario::new("Anafenza exiles a stolen attacker owned by an opponent when it dies")
        .interaction(&[names::ACT_OF_TREASON, names::MURDER])
        .battlefield(P0, &[ANAFENZA, names::MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::ACT_OF_TREASON, names::MURDER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.passes(),
            ME.attacks_with(ANAFENZA),
            ME.attacks_with(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.casts(names::MURDER),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    Scenario::new("Anafenza exiles nontoken creatures of both opponents in a three-player game")
        .seats(3)
        .interaction(&[names::MURDER])
        .battlefield(P0, &[ANAFENZA, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER, names::MURDER])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[WOLF])
        .actions(&[
            ME.casts(names::MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::MURDER),
            ME.targets(WOLF),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
            Player(P2).has(Zone::Exile, WOLF, 1),
            Player(P2).has(Zone::Graveyard, WOLF, 0),
        ]),
    Scenario::new("Anafenza lets an opponent's creature token die to the graveyard")
        .interaction(&[names::RAISE_THE_ALARM, names::MURDER])
        .battlefield(P0, &[ANAFENZA, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P1, &[names::RAISE_THE_ALARM])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(names::RAISE_THE_ALARM),
            Resolve,
            THEM.passes(),
            ME.casts(names::MURDER),
            ME.targets("Soldier Token"),
            THEM.controls("Soldier Token", 1),
            THEM.has(Zone::Exile, "Soldier Token", 0),
        ]),
    Scenario::new("Anafenza exiles an opponent's discarded creature card")
        .interaction(&[names::THOUGHTSEIZE])
        .battlefield(P0, &[ANAFENZA, SWAMP])
        .hand(P0, &[names::THOUGHTSEIZE])
        .hand(P1, &[BEARS])
        .actions(&[
            ME.casts(names::THOUGHTSEIZE),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    Scenario::new("Anafenza lets a milled land go to an opponent's graveyard")
        .interaction(&[names::TOME_SCOUR])
        .battlefield(P0, &[ANAFENZA, ISLAND])
        .hand(P0, &[names::TOME_SCOUR])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(names::TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, FOREST, 5),
            THEM.has(Zone::Exile, FOREST, 0),
        ]),
    Scenario::new("Anafenza exiles an animated land that dies as a creature")
        .interaction(&[names::MUTAVAULT, names::MURDER])
        .battlefield(P0, &[ANAFENZA, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[names::MUTAVAULT, ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.activates(names::MUTAVAULT, 1),
            Resolve,
            THEM.passes(),
            ME.casts(names::MURDER),
            ME.targets(names::MUTAVAULT),
            Resolve,
            THEM.has(Zone::Exile, names::MUTAVAULT, 1),
            THEM.has(Zone::Graveyard, names::MUTAVAULT, 0),
        ]),
    Scenario::new("Anafenza lets a creature card that is not a creature on the battlefield go to the graveyard")
        .interaction(&[names::ONE_WITH_THE_STARS, names::NATURALIZE])
        .battlefield(P0, &[ANAFENZA, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST])
        .hand(P0, &[names::ONE_WITH_THE_STARS, names::NATURALIZE])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(names::ONE_WITH_THE_STARS),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::NATURALIZE),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BANNER, CHOSEN_TYPE_COUNTERS),
    (FOG_BANK, NO_COMBAT_DAMAGE),
    (ZEGANA, GREATEST_POWER_COUNTERS),
    (ANAFENZA, GRAVEYARD_BY_ZONE),
];
