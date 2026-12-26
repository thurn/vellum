//! A cast trigger whose spell is one that targets the trigger's source ([CR 115.9b]): "An
//! object that looks for a '[spell or ability] that targets [something]' checks the current
//! state of that spell or ability's targets." And a trigger on activating an ability with such a target.
//!
//! Also an effect on the creatures of a player the spell targets, settled as it resolves
//! ([CR 611.2c]).
//!
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, THEM, stack};

use crate::{names, props};

const OTHER: &str = props::VANILLA.card;
const ERTHA: &str = names::ERTHA_JO_FRONTIER_MENTOR;
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_SORCERER;

/// Gnarlback Rhino's "Whenever you cast a spell that targets this creature, draw a card"
/// triggers for Giant Growth on it, and not for Giant Growth on another creature.
pub const TARGETS_THIS: &[Scenario] = &[
    Scenario::new("Gnarlback Rhino draws a card when Giant Growth targets it")
        .interaction(&[names::GIANT_GROWTH])
        .battlefield(P0, &[names::GNARLBACK_RHINO, OTHER, names::FOREST])
        .hand(P0, &[names::GIANT_GROWTH])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets(names::GNARLBACK_RHINO),
            // The trigger resolves first and draws the library's one Island.
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            ME.pt(names::GNARLBACK_RHINO, 7, 7),
        ]),
    Scenario::new("Gnarlback Rhino draws nothing when Giant Growth targets another creature")
        .interaction(&[names::GIANT_GROWTH])
        .battlefield(P0, &[names::GNARLBACK_RHINO, OTHER, names::FOREST])
        .hand(P0, &[names::GIANT_GROWTH])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets(OTHER),
            Resolve,
            ME.pt(OTHER, 5, 4),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // "Targets", not "targets only": a spell with two different targets, one of them the
    // Rhino, triggers it.
    Scenario::new("Gnarlback Rhino draws a card when Prey Upon targets it and another creature")
        .interaction(&[names::PREY_UPON])
        .battlefield(P0, &[names::GNARLBACK_RHINO, names::FOREST])
        .hand(P0, &[names::PREY_UPON])
        .battlefield(P1, &[OTHER])
        .actions(&[
            // The Rhino is the only creature of mine and the Elk the only other, so Prey Upon
            // takes both without asking.
            ME.casts(names::PREY_UPON),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            THEM.has(Zone::Graveyard, OTHER, 1),
        ]),
];

/// "Creatures target player controls get +2/+0 until end of turn." reads the spell's second
/// target, which need not control the first, and changes the creatures that player controls as
/// the spell resolves and no later ones ([CR 611.2c]): "the set of objects it affects is
/// determined when that continuous effect begins."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
pub const CREATURES_OF_A_TARGET_PLAYER: &[Scenario] = &[Scenario::new(
    "one player's creature is targeted and the other player's creatures get +2/+0",
)
.battlefield(
    P0,
    &[
        props::GREEN_CREATURE.card,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
    ],
)
.battlefield(P1, &[OTHER])
.hand(
    P0,
    &[names::HOW_TO_START_A_RIOT, props::COLORLESS_CREATURE.card],
)
.actions(&[
    ME.casts(names::HOW_TO_START_A_RIOT),
    ME.targets(OTHER),
    ME.targets_player(ME),
    Resolve,
    ME.pt(props::GREEN_CREATURE.card, 4, 2),
    THEM.pt(OTHER, 2, 1),
    ME.casts(props::COLORLESS_CREATURE.card),
    Resolve,
    ME.pt(props::COLORLESS_CREATURE.card, 0, 2),
])];

/// "Whenever you activate an ability that targets a creature or player, copy that ability. You may
/// choose new targets for the copy." ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)):
/// "a copy of an activated ability isn’t activated", so the copy is not copied again. Equip and
/// loyalty abilities are activated abilities, and a card in a graveyard is no creature.
pub const ACTIVATED: &[Scenario] = &[
    Scenario::new("Ertha Jo copies an ability that targets a player, with a new target")
        .interaction(&[PINGER])
        .battlefield(P0, &[ERTHA, PINGER])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets(props::FLIER.card),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            THEM.life(20),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Ertha Jo copies an ability that targets its controller")
        .interaction(&[PINGER])
        .battlefield(P0, &[ERTHA, PINGER])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(ME),
            stack(2),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Ertha Jo copies an ability whose source was sacrificed to pay for it")
        .interaction(&[names::AETHER_SPELLBOMB])
        .battlefield(P0, &[ERTHA, names::AETHER_SPELLBOMB, names::ISLAND])
        .battlefield(P1, &[props::FLIER.card, OTHER])
        .actions(&[
            ME.activates(names::AETHER_SPELLBOMB, 0),
            ME.targets(OTHER),
            stack(2),
            Resolve,
            ME.targets(props::FLIER.card),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, OTHER, 1),
            THEM.has(Zone::Hand, props::FLIER.card, 1),
        ]),
    Scenario::new("Ertha Jo ignores an ability that targets nothing")
        .interaction(&[names::AETHER_SPELLBOMB])
        .battlefield(P0, &[ERTHA, names::AETHER_SPELLBOMB, names::ISLAND])
        .library(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(names::AETHER_SPELLBOMB, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("Ertha Jo ignores an ability that targets a creature card in a graveyard")
        .interaction(&[names::DEATHRITE_SHAMAN])
        .battlefield(P0, &[ERTHA, names::DEATHRITE_SHAMAN, names::FOREST])
        .graveyard(P1, &[OTHER])
        .actions(&[
            ME.activates(names::DEATHRITE_SHAMAN, 2),
            stack(1),
            Resolve,
            ME.life(22),
        ]),
    Scenario::new("Ertha Jo ignores an opponent's ability")
        .interaction(&[PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ERTHA])
        .battlefield(P1, &[PINGER])
        .actions(&[
            THEM.activates(PINGER, 0),
            THEM.targets_player(ME),
            stack(1),
            Resolve,
            ME.life(19),
        ]),
    Scenario::new("Ertha Jo copies an equip ability")
        .battlefield(P0, &[ERTHA, names::LEONIN_SCIMITAR, OTHER, names::PLAINS])
        .actions(&[
            ME.activates(names::LEONIN_SCIMITAR, 1),
            ME.targets(OTHER),
            stack(2),
            Resolve,
            ME.targets(ERTHA),
            Resolve,
            ME.pt(ERTHA, 3, 5),
            Resolve,
            ME.pt(ERTHA, 2, 4),
        ]),
    // CR 702.177a: "'Exhaust — [Cost]: [Effect]' means '[Cost]: [Effect]. Activate only once.'"
    Scenario::new("Ertha Jo copies an exhaust ability with its X")
        .interaction(&[names::BOOMMOBILE])
        .battlefield(
            P0,
            &[
                ERTHA,
                names::BOOMMOBILE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(names::BOOMMOBILE, 1),
            ME.x(2),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Ertha Jo copies a loyalty ability")
        .interaction(&[names::AJANI_CALLER_OF_THE_PRIDE])
        .battlefield(P0, &[ERTHA, OTHER, names::AJANI_CALLER_OF_THE_PRIDE])
        .actions(&[
            ME.activates(names::AJANI_CALLER_OF_THE_PRIDE, 0),
            ME.target_count(1),
            ME.targets(ERTHA),
            stack(2),
            Resolve,
            ME.targets(ERTHA),
            Resolve,
            Resolve,
            ME.counters(ERTHA, CounterKind::PlusOne, 2),
            ME.has_loyalty(names::AJANI_CALLER_OF_THE_PRIDE, 5),
        ]),
];

/// "Spells your opponents cast that target this creature cost {2} more to cast."
const BOREAL: &str = names::BOREAL_ELEMENTAL;
const TRINISPHERE: &str = names::TRINISPHERE;

/// Out of Air's "This spell costs {2} less to cast if it targets a creature spell." A spell
/// is a creature spell on the stack, not a creature on the battlefield, and only a player who can
/// pay for the targets chosen may choose them ([CR 601.2f]). The same rule puts what the
/// targets change before a minimum such as Trinisphere's.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const COSTS_LESS_FOR_A_CREATURE_SPELL: &[Scenario] = &[
    // Two Islands pay only the reduced cost, so of the Bears spell and the Lightning Bolt only
    // the Bears can be countered.
    Scenario::new("Out of Air costs two less to counter a creature spell")
        .interaction(&[names::LIGHTNING_BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[names::OUT_OF_AIR])
        .battlefield(P1, &[names::FOREST, names::FOREST, names::MOUNTAIN])
        .hand(P1, &[names::GRIZZLY_BEARS, names::LIGHTNING_BOLT])
        .actions(&[
            THEM.casts(names::GRIZZLY_BEARS),
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets_player(ME),
            ME.casts(names::OUT_OF_AIR),
            Resolve,
            THEM.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
            ME.tapped(names::ISLAND, 2),
            // Nobody can respond now, so the Bolt has resolved too.
            ME.life(17),
        ]),
    // A creature on the battlefield is no creature spell, so with two Islands the Bolt can't
    // be countered.
    Scenario::new("Out of Air is not cheaper for a creature on the battlefield")
        .interaction(&[names::LIGHTNING_BOLT, PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, PINGER])
        .hand(P0, &[names::OUT_OF_AIR])
        .battlefield(P1, &[names::MOUNTAIN, OTHER])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .actions(&[
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets_player(ME),
            // After the ping P0 holds priority with nothing to do but pass, so P1 is next.
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            THEM.deciding(DecisionKind::Priority, 1),
            Resolve,
            ME.life(17),
            ME.has(Zone::Hand, names::OUT_OF_AIR, 1),
        ]),
    // The reduction comes before Trinisphere's minimum, so the reduced cost is {1}{U}{U} and
    // two Islands can't pay it.
    Scenario::new("Out of Air can't be cast with two Islands under Trinisphere")
        .interaction(&[TRINISPHERE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[names::OUT_OF_AIR])
        .battlefield(
            P1,
            &[TRINISPHERE, names::FOREST, names::FOREST, names::FOREST],
        )
        .hand(P1, &[names::GRIZZLY_BEARS])
        .actions(&[
            THEM.casts(names::GRIZZLY_BEARS),
            Action::Assert {
                assertion: Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: names::OUT_OF_AIR,
                    available: false,
                },
            },
        ]),
];

/// The increase of Boreal Elemental's rule comes before a minimum too (see [CR 601.2f]):
/// Lightning Bolt aimed at the Elemental costs {2}{R} under Trinisphere, not the minimum's three
/// mana and two more.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const COSTS_MORE_UNDER_A_MINIMUM: &[Scenario] =
    &[
        Scenario::new(
            "Lightning Bolt pays three mana to target Boreal Elemental under Trinisphere",
        )
        .interaction(&[BOREAL, TRINISPHERE, names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[BOREAL, TRINISPHERE])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BOREAL),
            Resolve,
            ME.tapped(names::MOUNTAIN, 3),
        ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::GNARLBACK_RHINO, TARGETS_THIS),
    (names::HOW_TO_START_A_RIOT, CREATURES_OF_A_TARGET_PLAYER),
    (ERTHA, ACTIVATED),
    (names::OUT_OF_AIR, COSTS_LESS_FOR_A_CREATURE_SPELL),
    (BOREAL, COSTS_MORE_UNDER_A_MINIMUM),
];
