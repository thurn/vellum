//! Abilities a permanent gives others and rules it makes for everyone: riot granted to an
//! entering permanent ([CR 614.12]), a granted requirement to attack and one an effect makes of
//! every creature ([CR 508.1d]), spells and abilities that can't be countered ([CR 701.6a]), and
//! a tax on the spells of a card type chosen after a look at an opponent's hand.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
//! [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const PUNK: &str = names::SPIDER_PUNK;
const SPIDER: &str = names::GIANT_SPIDER;
const BEARS: &str = names::GRIZZLY_BEARS;
const PINGER: &str = names::PRODIGAL_PYROMANCER;
const HEALER: &str = names::SAMITE_HEALER;
const STIFLE: &str = names::STIFLE;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const UNSUMMON: &str = names::UNSUMMON;
const BOLT: &str = names::LIGHTNING_BOLT;
const CARNAGE: &str = names::CARNAGE_CRIMSON_CHAOS;
const MAXIMUM: &str = names::MAXIMUM_CARNAGE;
const GOBLIN: &str = names::RAGING_GOBLIN;
const ARACHNE: &str = names::ARACHNE_PSIONIC_WEAVER;
/// Fountain of Youth, a {0} artifact.
const FOUNTAIN: &str = names::FOUNTAIN_OF_YOUTH;

/// Spider-Punk with four Forests to cast another Spider.
const fn with_punk(name: &'static str, cards: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(
            P0,
            &[
                PUNK,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, cards)
}

/// "Other Spiders you control have riot.", "Spells and abilities can't be countered."
pub const PUNK_SCENARIOS: &[Scenario] = &[
    with_punk(
        "A Spider enters under Spider-Punk with riot's counter",
        &[SPIDER],
    )
    .actions(&[
        ME.casts(SPIDER),
        Resolve,
        ME.yes(),
        ME.counters(SPIDER, CounterKind::PlusOne, 1),
        ME.pt(SPIDER, 3, 5),
    ]),
    with_punk(
        "A Spider that declines riot's counter attacks at once",
        &[SPIDER],
    )
    .actions(&[
        ME.casts(SPIDER),
        Resolve,
        ME.no(),
        ME.counters(SPIDER, CounterKind::PlusOne, 0),
        ME.attacks_with(SPIDER),
        ME.done_attacking(),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ]),
    with_punk(
        "A creature that is no Spider has no riot under Spider-Punk",
        &[BEARS],
    )
    .actions(&[
        ME.casts(BEARS),
        Resolve,
        ME.controls(BEARS, 1),
        ME.counters(BEARS, CounterKind::PlusOne, 0),
    ]),
    Scenario::new("Spider-Punk keeps an opponent's spell from being countered")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PUNK, names::ISLAND, names::ISLAND])
        .hand(P0, &[COUNTERSPELL])
        .battlefield(P1, &[names::FOREST; 2])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(COUNTERSPELL),
            // Counterspell resolves without countering anything, and then the creature spell.
            Resolve,
            ME.has(Zone::Graveyard, COUNTERSPELL, 1),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("Spider-Punk keeps an activated ability from being countered")
        .interaction(&[STIFLE, PINGER])
        .battlefield(P0, &[PUNK, PINGER])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            THEM.casts(STIFLE),
            // Stifle resolves without countering anything, and then the ability.
            Resolve,
            THEM.has(Zone::Graveyard, STIFLE, 1),
            THEM.life(19),
        ]),
    Scenario::new("Spider-Punk keeps damage outside combat from being prevented")
        .interaction(&[PINGER, HEALER])
        .battlefield(P0, &[PUNK, PINGER])
        .battlefield(P1, &[HEALER])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            THEM.activates(HEALER, 0),
            THEM.targets_player(THEM),
            // The shield resolves first, and then the damage it can't prevent.
            Resolve,
            Resolve,
            THEM.life(19),
        ]),
    // CR 608.2b: the rules remove a spell whose only target is illegal, so nothing counters it.
    Scenario::new("Under Spider-Punk a spell with no legal target still does nothing")
        .interaction(&[BOLT, UNSUMMON])
        .battlefield(P0, &[PUNK, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS, names::ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// The creature Carnage returned attacks each combat if able, and is sacrificed once it deals
/// combat damage to a player.
pub const CARNAGE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("The creature Carnage returned must attack and is sacrificed for its damage")
            .battlefield(
                P0,
                &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
            )
            .hand(P0, &[CARNAGE])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.casts(CARNAGE),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                // Carnage or the returned creature: finishing with neither is not offered.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// "Until your next turn, each creature attacks each combat if able and attacks a player other
/// than you if able."
pub const MAXIMUM_SCENARIOS: &[Scenario] = &[
    Scenario::new("Under Maximum Carnage an opponent's creatures attack, new ones included")
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[MAXIMUM])
        .battlefield(P1, &[BEARS, names::MOUNTAIN])
        .hand(P1, &[GOBLIN])
        .actions(&[
            ME.casts(MAXIMUM),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(GOBLIN),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Finishing without both is not offered, so the Goblin follows with no choice.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(17),
        ]),
    Scenario::new("Maximum Carnage has its controller's own creatures attack the opponent")
        .interaction(&[PINGER])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .permanents(P0, &[Permanent::new(BEARS), Permanent::new(PINGER)])
        .hand(P0, &[MAXIMUM])
        .actions(&[
            ME.casts(MAXIMUM),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
];

/// "As Arachne enters, look at an opponent's hand, then choose a card type other than creature.
/// Spells of the chosen type cost {1} more to cast."
pub const ARACHNE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Arachne naming artifact taxes both players' artifact spells")
            .interaction(&[FOUNTAIN, BOLT])
            .battlefield(P0, &[names::PLAINS; 6])
            .hand(P0, &[ARACHNE, FOUNTAIN])
            .battlefield(P1, &[names::PLAINS; 3])
            .hand(P1, &[FOUNTAIN, COUNTERSPELL, BEARS, BOLT])
            .actions(&[
                ME.casts(ARACHNE),
                Resolve,
                // Every card type a game can contain but creature.
                ME.deciding(DecisionKind::ChooseObject, 8),
                ME.chooses_named("Artifact"),
                ME.casts(FOUNTAIN),
                ME.tapped(names::PLAINS, 4),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(FOUNTAIN),
                THEM.tapped(names::PLAINS, 1),
                Resolve,
                THEM.controls(FOUNTAIN, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PUNK, PUNK_SCENARIOS),
    (CARNAGE, CARNAGE_SCENARIOS),
    (MAXIMUM, MAXIMUM_SCENARIOS),
    (ARACHNE, ARACHNE_SCENARIOS),
];
