//! Five static clauses: a creature that can't attack its owner ([CR 508.1c]), creatures that are
//! only the chosen type ([CR 205.1a]), an emblem that sets power and toughness ([CR 613.7a]), a
//! creature with a legendary Equipment attached to it ([CR 301.5]), and historic lands played from
//! the top of a library ([CR 305.1]).
//!
//! [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
//! [CR 301.5]: https://yawgatog.com/resources/magic-rules/#R3015
//! [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 613.7a]: https://yawgatog.com/resources/magic-rules/#R6137a

use vellum_card::Subtype;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const ALEXIOS: &str = names::ALEXIOS_DEIMOS_OF_KOSMOS;
const CONSPIRACY: &str = names::CONSPIRACY;
const TRIAD: &str = names::THE_CAPITOLINE_TRIAD;
const KASSANDRA: &str = names::KASSANDRA_EAGLE_BEARER;
const SKULL: &str = names::CRYSTAL_SKULL_ISU_SPYGLASS;
const SPEAR: &str = names::SHADOWSPEAR;
const EMRAKUL: &str = names::EMRAKUL_THE_AEONS_TORN;
const BLIGHTSTEEL: &str = names::BLIGHTSTEEL_COLOSSUS;
const MYR: &str = names::SILVER_MYR;
const OTHER_MYR: &str = names::COPPER_MYR;
const GROUND: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;

/// Player 0 casts Alexios in turn 1, and player 1 gains control of him in the upkeep of turn 2.
/// He starts in the hand because an oracle would play the upkeep of turn 1 with him.
const ALEXIOS_CHANGES_HANDS: Scenario = Scenario::setup()
    .hand(P0, &[ALEXIOS])
    .battlefield(P0, &[names::MOUNTAIN; 4])
    .battlefield(P1, &[GROUND]);

/// The one player to attack is its owner, so it stays home though it attacks each combat if able.
/// It attacks its owner's planeswalker if there is one, and it has to.
pub const ATTACKS_NOT_ITS_OWNER: &[Scenario] = &[
    ALEXIOS_CHANGES_HANDS
        .titled("Alexios stays home when only his owner could be attacked")
        .actions(&[
            ME.casts(ALEXIOS),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.controls(ALEXIOS, 1),
            THEM.pt(ALEXIOS, 5, 5),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the other creature.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(GROUND),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(GROUND, 1),
            THEM.attacking(ALEXIOS, 0),
        ]),
    ALEXIOS_CHANGES_HANDS
        .titled("Alexios has to attack his owner's planeswalker")
        .battlefield(
            P0,
            &[
                WALKER,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(ALEXIOS),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // He and the other creature, and no way to be done without him.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(ALEXIOS),
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.controls(WALKER, 0),
        ]),
];

/// With a third player, the player who controls Alexios has to attack that player with him.
pub const ATTACKS_ANOTHER_PLAYER: &[Scenario] =
    &[
        Scenario::new("Alexios attacks the player who isn't his owner")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[props::FLIER.card])
            .command_zone(P1, &[props::FLIER.card])
            .command_zone(P2, &[props::FLIER.card])
            .library(P0, &[names::PLAINS, names::PLAINS])
            .library(P1, &[names::PLAINS, names::PLAINS])
            .library(P2, &[names::PLAINS, names::PLAINS])
            .hand(P0, &[ALEXIOS])
            .battlefield(P0, &[names::MOUNTAIN; 4])
            .battlefield(P1, &[GROUND])
            .actions(&[
                ME.casts(ALEXIOS),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(ALEXIOS),
                Player(P1).done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P0).life(40),
                Player(P2).life(35),
            ]),
    ];

/// Conspiracy replaces the creature types of what its controller controls, and a second one with
/// another type, which entered later, replaces that type.
pub const ONLY_THE_CHOSEN_TYPE: &[Scenario] = &[
    Scenario::new("Conspiracy makes your creatures only the chosen type")
        .battlefield(
            P0,
            &[
                GROUND,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[props::FLIER.card, BEARS])
        .hand(P0, &[CONSPIRACY])
        .actions(&[
            ME.casts(CONSPIRACY),
            Resolve,
            ME.chooses_named("Bear"),
            ME.has_subtype(GROUND, Subtype::Bear, true),
            ME.has_subtype(GROUND, Subtype::Elk, false),
            THEM.has_subtype(props::FLIER.card, Subtype::Spirit, true),
            THEM.has_subtype(props::FLIER.card, Subtype::Bear, false),
        ]),
    Scenario::new("The later of two Conspiracies decides the type")
        .battlefield(
            P0,
            &[
                props::FLIER.card,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[GROUND, BEARS])
        .hand(P0, &[CONSPIRACY, CONSPIRACY])
        .actions(&[
            ME.casts(CONSPIRACY),
            Resolve,
            ME.chooses_named("Bear"),
            ME.casts(CONSPIRACY),
            Resolve,
            ME.chooses_named("Elk"),
            ME.has_subtype(props::FLIER.card, Subtype::Elk, true),
            ME.has_subtype(props::FLIER.card, Subtype::Bear, false),
            ME.has_subtype(props::FLIER.card, Subtype::Spirit, false),
        ]),
    Scenario::new("A creature card in the library is a card of the chosen type")
        .interaction(&[names::BOGGART_HARBINGER])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .library(P0, &[names::SWAMP, BEARS, names::SWAMP])
        .hand(P0, &[CONSPIRACY, names::BOGGART_HARBINGER])
        .actions(&[
            ME.casts(CONSPIRACY),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.casts(names::BOGGART_HARBINGER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(BEARS),
            ME.library_top(&[BEARS]),
        ]),
];

/// The emblem of The Capitoline Triad for historic cards of total mana value 30 in the graveyard.
const EMBLEM_FOR_THIRTY: Scenario = Scenario::setup()
    .interaction(&[names::OVINIZE, EMRAKUL])
    .battlefield(P0, &[TRIAD, BEARS])
    .graveyard(P0, &[EMRAKUL, EMRAKUL]);

/// The cost takes historic cards of total mana value 30 or more, and no fewer.
pub const EXILES_THIRTY: &[Scenario] = &[
    EMBLEM_FOR_THIRTY
        .titled("The Triad exiles historic cards of total mana value exactly 30")
        .interaction(&[EMRAKUL, BLIGHTSTEEL, MYR])
        .graveyard(P0, &[EMRAKUL, BLIGHTSTEEL, MYR, props::EQUIPMENT.card])
        .actions(&[
            ME.can_activate(TRIAD, true),
            ME.activates(TRIAD, 1),
            // Every card is needed.
            Resolve,
            ME.has_cards(Zone::Exile, 4),
            ME.pt(TRIAD, 9, 9),
            ME.pt(BEARS, 9, 9),
        ]),
    EMBLEM_FOR_THIRTY
        .titled("The Triad's ability is not offered for a total mana value of 29")
        .interaction(&[EMRAKUL, BLIGHTSTEEL, MYR])
        .hand(P0, &[names::ISLAND])
        .graveyard(P0, &[EMRAKUL, BLIGHTSTEEL, MYR, BEARS])
        .actions(&[ME.can_activate(TRIAD, false)]),
    EMBLEM_FOR_THIRTY
        .titled("The Triad's cost leaves a historic card it doesn't need")
        .interaction(&[EMRAKUL, OTHER_MYR])
        .graveyard(P0, &[EMRAKUL, EMRAKUL, OTHER_MYR])
        .actions(&[
            ME.activates(TRIAD, 1),
            ME.picks_up_to(EMRAKUL),
            Resolve,
            ME.has(Zone::Exile, EMRAKUL, 2),
            ME.has(Zone::Graveyard, OTHER_MYR, 1),
            ME.pt(BEARS, 9, 9),
        ]),
];

/// The emblem applies in timestamp order with what else sets power and toughness, and counters
/// apply after it.
pub const SETS_IN_TIMESTAMP_ORDER: &[Scenario] = &[
    EMBLEM_FOR_THIRTY
        .titled("The Triad's emblem overwrites an earlier Ovinize, and counters add to it")
        .interaction(&[names::OVINIZE, EMRAKUL, OTHER_MYR])
        .graveyard(P0, &[EMRAKUL, EMRAKUL, OTHER_MYR])
        .battlefield(P0, &[])
        .permanents(
            P0,
            &[
                Permanent::new(TRIAD),
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::OVINIZE])
        .actions(&[
            ME.casts(names::OVINIZE),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 1, 2),
            ME.activates(TRIAD, 1),
            ME.picks_up_to(EMRAKUL),
            Resolve,
            ME.pt(BEARS, 10, 10),
        ]),
    EMBLEM_FOR_THIRTY
        .titled("A later Ovinize overwrites the Triad's emblem")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[TRIAD, BEARS, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::OVINIZE])
        .actions(&[
            ME.activates(TRIAD, 1),
            Resolve,
            ME.pt(BEARS, 9, 9),
            ME.casts(names::OVINIZE),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 0, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(BEARS, 9, 9),
        ]),
];

/// Player 0's Kassandra beside a creature, with two lands to equip it.
const EQUIPPING: Scenario = Scenario::setup()
    .interaction(&[SPEAR])
    .battlefield(
        P0,
        &[KASSANDRA, GROUND, SPEAR, names::PLAINS, names::PLAINS],
    )
    .library(P0, &[names::PLAINS, names::PLAINS]);

/// A creature with a legendary Equipment attached to it that deals combat damage to a player
/// draws a card, and one with another Equipment doesn't. The trigger asks as the damage is dealt,
/// though the creature dies to the same combat.
pub const DRAWS_FOR_A_LEGENDARY_EQUIPMENT: &[Scenario] = &[
    EQUIPPING
        .titled("A creature with a legendary Equipment draws a card for Kassandra's controller")
        .actions(&[
            ME.activates(SPEAR, 2),
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(KASSANDRA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 1),
        ]),
    EQUIPPING
        .titled("An Equipment that isn't legendary draws no card")
        .interaction(&[])
        .battlefield(
            P0,
            &[KASSANDRA, GROUND, props::EQUIPMENT.card, names::PLAINS],
        )
        .actions(&[
            ME.activates(props::EQUIPMENT.card, 1),
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.has_cards(Zone::Hand, 0),
        ]),
    EQUIPPING
        .titled("The equipped creature draws a card though it dies in the same combat")
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(SPEAR, 2),
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GROUND, 0),
            THEM.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// Crystal Skull lets its controller play a legendary land from the top of their library as the
/// turn's land, not a basic one, and cast an artifact from there.
pub const PLAYS_HISTORIC_CARDS: &[Scenario] = &[
    Scenario::new("Crystal Skull plays a legendary land from the top of the library")
        .interaction(&[names::KARAKAS])
        .battlefield(P0, &[SKULL])
        .library(P0, &[names::KARAKAS, names::KARAKAS, names::PLAINS])
        .actions(&[
            ME.plays(names::KARAKAS),
            ME.controls(names::KARAKAS, 1),
            // It was the turn's land, so the other one stays.
            ME.library_top(&[names::KARAKAS]),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(names::KARAKAS, 1),
        ]),
    Scenario::new("Crystal Skull doesn't play a basic land and casts an artifact")
        .interaction(&[MYR])
        .battlefield(P0, &[SKULL, names::ISLAND])
        .library(P0, &[MYR, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(MYR),
            Resolve,
            ME.controls(MYR, 1),
            ME.library_top(&[names::PLAINS]),
            // Passing, or the Island in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ALEXIOS, ATTACKS_NOT_ITS_OWNER),
    (ALEXIOS, ATTACKS_ANOTHER_PLAYER),
    (CONSPIRACY, ONLY_THE_CHOSEN_TYPE),
    (TRIAD, EXILES_THIRTY),
    (TRIAD, SETS_IN_TIMESTAMP_ORDER),
    (KASSANDRA, DRAWS_FOR_A_LEGENDARY_EQUIPMENT),
    (SKULL, PLAYS_HISTORIC_CARDS),
];
