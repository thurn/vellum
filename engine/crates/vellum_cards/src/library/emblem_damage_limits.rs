//! An emblem that prevents all but some of the damage a source would deal to its player or a
//! planeswalker they control ([CR 114.2], [CR 615.10]), and the other abilities of the planeswalker
//! that gives it.
//!
//! [CR 114.2]: https://yawgatog.com/resources/magic-rules/#R1142
//! [CR 615.10]: https://yawgatog.com/resources/magic-rules/#R61510

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const AJANI: &str = names::AJANI_STEADFAST;
const EMBLEM: &str = "Ajani Steadfast Emblem";

const WALKER: &str = props::PLANESWALKER.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const SHOCK: &str = names::SHOCK;
const BEAST: &str = names::QUESTING_BEAST;
const GIDEON: &str = names::GIDEON_ALLY_OF_ZENDIKAR;
const CONFISCATE: &str = names::CONFISCATE;
const MAGMAQUAKE: &str = names::MAGMAQUAKE;
const TWIN_GODS: &str = names::DICTATE_OF_THE_TWIN_GODS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Ajani with one loyalty counter more than the emblem costs, and another planeswalker.
const AJANI_AND_WALKER: &[Permanent] = &[
    Permanent::new(AJANI).counters(CounterKind::Loyalty, 8),
    Permanent::new(WALKER),
];

/// The answer to which player the creature `attacker` just chose attacks.
const fn attacks(attacker: Player, player: Seat) -> Action {
    attacker.answers(DecisionKind::AttackTarget, Pick::Player { player })
}

/// You have Ajani, ready to give you the emblem on turn 1, another planeswalker, and libraries
/// that last until turn 3.
const fn emblem(name: &'static str) -> Scenario {
    Scenario::new(name)
        .permanents(P0, AJANI_AND_WALKER)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
}

/// "You get an emblem with 'If a source would deal damage to you or a planeswalker you control,
/// prevent all but 1 of that damage.'" Each source's damage is limited by itself ([CR 615.10]): "It
/// will apply separately to damage from other applicable events that would happen at the same time,
/// or at a different time."
///
/// [CR 615.10]: https://yawgatog.com/resources/magic-rules/#R61510
const EMBLEM_LEAVES_ONE: &[Scenario] = &[
    emblem("Each attacking creature deals 1 damage to the emblem's player")
        .battlefield(P1, &[WOLF, BEARS])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WOLF),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
        ]),
    emblem("Attackers of a player and of a planeswalker each deal 1 damage at once")
        .battlefield(P1, &[WOLF, BEARS, SAMBAR])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WOLF),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            THEM.attacks_with(BEARS),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            THEM.attacks_with(SAMBAR),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(WALKER, 1),
            ME.life(19),
        ]),
    // Ajani himself is a planeswalker his emblem protects while he has loyalty left.
    emblem("Each spell in turn deals 1 damage to the emblem's player and planeswalkers")
        .interaction(&[SHOCK])
        .permanents(
            P0,
            &[
                Permanent::new(AJANI).counters(CounterKind::Loyalty, 9),
                Permanent::new(WALKER),
            ],
        )
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[SHOCK; 5])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
            THEM.casts(SHOCK),
            THEM.targets(WALKER),
            Resolve,
            THEM.casts(SHOCK),
            THEM.targets(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 1),
            THEM.casts(SHOCK),
            THEM.targets(AJANI),
            Resolve,
            ME.has_loyalty(AJANI, 1),
        ]),
    // The ruling: "The emblem's ability doesn't consider who controls the source".
    emblem(
        "The emblem outlasts Ajani and limits its player's own source, and no opponent's damage",
    )
    .interaction(&[SHOCK])
    .permanents(
        P0,
        &[Permanent::new(AJANI).counters(CounterKind::Loyalty, 7)],
    )
    .battlefield(P0, &[MOUNTAIN; 3])
    .battlefield(P1, &[WALKER])
    .hand(P0, &[SHOCK; 3])
    .actions(&[
        ME.activates(AJANI, 2),
        Resolve,
        ME.has(Zone::Graveyard, AJANI, 1),
        ME.casts(SHOCK),
        ME.targets_player(ME),
        Resolve,
        ME.life(19),
        ME.casts(SHOCK),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(18),
        ME.casts(SHOCK),
        ME.targets(WALKER),
        Resolve,
        THEM.has_loyalty(WALKER, 1),
    ]),
    emblem("The emblem protects no creature its player controls")
        .interaction(&[SHOCK])
        .battlefield(P0, &[BEARS, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    emblem("One source deals 1 damage to each planeswalker of the emblem's player")
        .interaction(&[MAGMAQUAKE, GIDEON])
        .permanents(
            P0,
            &[
                Permanent::new(AJANI).counters(CounterKind::Loyalty, 9),
                Permanent::new(WALKER),
            ],
        )
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[GIDEON])
        .hand(P0, &[MAGMAQUAKE])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            ME.casts(MAGMAQUAKE),
            ME.x(2),
            Resolve,
            ME.has_loyalty(WALKER, 2),
            ME.has_loyalty(AJANI, 1),
            THEM.has_loyalty(GIDEON, 2),
        ]),
    emblem("A planeswalker whose control the emblem's player gains is protected")
        .interaction(&[SHOCK, CONFISCATE])
        .permanents(
            P0,
            &[Permanent::new(AJANI).counters(CounterKind::Loyalty, 7)],
        )
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 6)],
        )
        .hand(P0, &[SHOCK, SHOCK, CONFISCATE])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(WALKER),
            Resolve,
            THEM.has_loyalty(WALKER, 4),
            ME.casts(CONFISCATE),
            ME.targets(WALKER),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 3),
        ]),
    emblem("A planeswalker whose control the emblem's player loses is not protected")
        .interaction(&[SHOCK, CONFISCATE])
        .battlefield(
            P1,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN],
        )
        .hand(P1, &[SHOCK, CONFISCATE])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CONFISCATE),
            THEM.targets(WALKER),
            Resolve,
            THEM.casts(SHOCK),
            THEM.targets(WALKER),
            Resolve,
            THEM.has_loyalty(WALKER, 1),
        ]),
    // "If unpreventable damage would be dealt, any applicable prevention effects are still applied
    // to it. Those effects won't prevent any damage" (see CR 615.12).
    emblem("Combat damage that can't be prevented is dealt in full to the emblem's player")
        .interaction(&[BEAST])
        // Ajani is gone, so the Beast's own ability finds no planeswalker to deal damage to.
        .permanents(
            P0,
            &[Permanent::new(AJANI).counters(CounterKind::Loyalty, 7)],
        )
        .battlefield(P1, &[BEAST])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEAST),
            advance_to(2, TurnStep::DeclareBlockers),
            ME.life(20),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(16),
        ]),
    // The player dealt the damage orders the two effects (see CR 616.1).
    emblem("The emblem before Dictate of the Twin Gods leaves 2 damage, and after it 1")
        .interaction(&[SHOCK, TWIN_GODS])
        .battlefield(P0, &[TWIN_GODS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOCK, SHOCK])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.picks(EMBLEM),
            ME.life(18),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.picks(TWIN_GODS),
            ME.life(17),
        ]),
    Scenario::new("Of three players, the emblem limits the damage to its own alone")
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[props::FLIER.card])
        .command_zone(P1, &[props::FLIER.card])
        .command_zone(P2, &[props::FLIER.card])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .life(P0, 20)
        .life(P2, 20)
        .permanents(P0, AJANI_AND_WALKER)
        .battlefield(P1, &[WOLF, BEARS])
        .actions(&[
            ME.activates(AJANI, 2),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WOLF),
            attacks(THEM, P0),
            THEM.attacks_with(BEARS),
            attacks(THEM, P2),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(19),
            Player(P2).life(18),
        ]),
    Scenario::new("Ajani gives a loyalty counter to each other planeswalker you control")
        .battlefield(P0, &[AJANI, WALKER, BEARS])
        .battlefield(P1, &[WALKER, SAMBAR])
        .actions(&[
            ME.activates(AJANI, 1),
            Resolve,
            ME.has_loyalty(AJANI, 2),
            ME.has_loyalty(WALKER, 4),
            ME.pt(BEARS, 3, 3),
            THEM.has_loyalty(WALKER, 3),
            THEM.counters(SAMBAR, CounterKind::PlusOne, 0),
        ]),
    // The ruling: "If a permanent you control is both a creature and a planeswalker, Ajani's second
    // ability will put both a +1/+1 counter and a loyalty counter on it."
    Scenario::new("A creature that is a planeswalker gets both of Ajani's counters")
        .interaction(&[GIDEON])
        .battlefield(P0, &[AJANI, GIDEON])
        .actions(&[
            ME.activates(GIDEON, 0),
            Resolve,
            ME.activates(AJANI, 1),
            Resolve,
            ME.has_loyalty(GIDEON, 6),
            ME.counters(GIDEON, CounterKind::PlusOne, 1),
            ME.pt(GIDEON, 6, 6),
        ]),
    Scenario::new("Ajani's first ability needs no target")
        .battlefield(P0, &[AJANI, BEARS])
        .actions(&[
            ME.activates(AJANI, 0),
            ME.target_count(0),
            Resolve,
            ME.has_loyalty(AJANI, 5),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Ajani's first ability gives lifelink and vigilance until end of turn")
        .battlefield(P0, &[AJANI, BEARS])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(AJANI, 0),
            // The one creature is the target.
            ME.target_count(1),
            Resolve,
            ME.pt(BEARS, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(BEARS, 0),
            ME.life(23),
            THEM.life(17),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(BEARS, 2, 2),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(AJANI, EMBLEM_LEAVES_ONE)];
