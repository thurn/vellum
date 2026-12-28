//! Attacks that one opponent makes or must make and another does not ([CR 508.6]): whether a player
//! attacked you during their last turn or this combat, an opponent with more life than another,
//! attackers of yours that nobody blocked ([CR 603.2c]), a requirement to attack the opponent with
//! the most life ([CR 508.1d]) and a cost to attack for each counter ([CR 508.1h]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AVENGE: &str = names::AVENGE;
const BREENA: &str = names::BREENA_THE_DEMAGOGUE;
const JEWEL: &str = names::COVETED_JEWEL;
const COMMANDO: &str = names::FIREMANE_COMMANDO;
const GALACTUS: &str = names::GALACTUS_DEVOURER_OF_WORLDS;
const NILS: &str = names::NILS_DISCIPLINE_ENFORCER;
const SURFER: &str = names::SILVER_SURFER_GALACTUSS_HERALD;
const WALK: &str = names::TIME_WALK;

/// A 2/1 and a 2/2.
const ELK: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

const FOUR_PLAINS: [&str; 4] = [PLAINS; 4];
const FIVE_ISLANDS: [&str; 5] = [ISLAND; 5];

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// Avenge costs {2} less after the opponent's attack. With four lands and a land in hand, the
/// player who may cast it chooses among the spell, the land and passing, and otherwise among two.
pub(super) const ATTACKED_LAST_TURN: &[Scenario] = &[
    Scenario::new("Avenge costs less after an opponent attacked during their last turn")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &FOUR_PLAINS)
        .battlefield(P1, &[ELK, BEARS])
        .hand(P0, &[AVENGE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            THEM.attacks_with(ELK),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.life(18),
            ME.casts(AVENGE),
            Resolve,
            THEM.controls(ELK, 0),
            THEM.controls(BEARS, 0),
            ME.life(20),
        ]),
    Scenario::new("Avenge costs its full price when nobody attacked")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &FOUR_PLAINS)
        .battlefield(P1, &[ELK])
        .hand(P0, &[AVENGE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("An extra turn without an attack is the opponent's last turn for Avenge")
        .interaction(&[WALK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &FOUR_PLAINS)
        .battlefield(P1, &[ELK, ISLAND, ISLAND])
        .hand(P0, &[AVENGE])
        .hand(P1, &[WALK])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(WALK),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ELK),
            advance_to(3, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            ME.life(18),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// Breena's controller and another opponent attack the opponent who has more life than the other,
/// and then the one who has less.
pub(super) const AHEAD_OF_ANOTHER: &[Scenario] = &[
    Scenario::new("The attacker of the opponent with more life draws, and Breena grows")
        .seats(3)
        .at(2, P1, TurnStep::BeginningOfCombat)
        .life(P1, 10)
        .battlefield(P0, &[BREENA])
        .battlefield(P1, &[ELK])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            Player(P1).attacks_with(ELK),
            attacks(Player(P1), Player(P2)),
            stack(1),
            Resolve,
            Player(P1).has(Zone::Hand, ISLAND, 1),
            Player(P0).has_cards(Zone::Hand, 0),
            Player(P0).counters(BREENA, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("An attack on the opponent with less life gives nothing")
        .seats(3)
        .life(P1, 10)
        .battlefield(P0, &[BREENA])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.attacks_with(BREENA),
            attacks(ME, Player(P1)),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(9),
            ME.has_cards(Zone::Hand, 0),
            ME.counters(BREENA, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("With one opponent there is no other for them to be ahead of")
        .battlefield(P0, &[BREENA])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.attacks_with(BREENA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.has_cards(Zone::Hand, 0),
            ME.counters(BREENA, CounterKind::PlusOne, 0),
        ]),
];

/// The Jewel starts tapped, so that untapping it shows.
const JEWEL_AT_RISK: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::BeginningOfCombat)
    .permanents(P0, &[Permanent::new(JEWEL).tapped()])
    .library(P1, &FIVE_ISLANDS);

pub(super) const NOBODY_BLOCKED: &[Scenario] = &[
    JEWEL_AT_RISK
        .titled("Two unblocked attackers take the Jewel and draw three cards once")
        .battlefield(P1, &[ELK, BEARS])
        .actions(&[
            THEM.attacks_with(ELK),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.has(Zone::Hand, ISLAND, 3),
            THEM.controls(JEWEL, 1),
            THEM.tapped(JEWEL, 0),
            ME.life(16),
        ]),
    JEWEL_AT_RISK
        .titled("An attack on a planeswalker does not take the Jewel")
        .battlefield(P0, &[WALKER])
        .battlefield(P1, &[ELK])
        .actions(&[
            THEM.attacks_with(ELK),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.has_cards(Zone::Hand, 0),
            ME.controls(JEWEL, 1),
        ]),
    JEWEL_AT_RISK
        .titled("A blocked attacker does not take the Jewel")
        .battlefield(P0, &[BEARS])
        .battlefield(P1, &[ELK])
        .actions(&[
            THEM.attacks_with(ELK),
            ME.chooses(DecisionKind::Blocker, BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.has_cards(Zone::Hand, 0),
            ME.controls(JEWEL, 1),
        ]),
    JEWEL_AT_RISK
        .titled("An attack on another player does not take the Jewel")
        .seats(3)
        .battlefield(P1, &[ELK])
        .actions(&[
            Player(P1).attacks_with(ELK),
            attacks(Player(P1), Player(P2)),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P1).has_cards(Zone::Hand, 0),
            Player(P0).controls(JEWEL, 1),
        ]),
];

/// The ability triggers on every attack by another player with two or more creatures.
pub(super) const NONE_ATTACKED_YOU: &[Scenario] = &[
    Scenario::new("Another player who attacks a third with two creatures draws a card")
        .seats(3)
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[COMMANDO])
        .battlefield(P1, &[ELK, BEARS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            Player(P1).attacks_with(ELK),
            attacks(Player(P1), Player(P2)),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), Player(P2)),
            stack(1),
            Resolve,
            Player(P1).has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("One attacker among two that attacked you is enough to draw nothing")
        .seats(3)
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[COMMANDO])
        .battlefield(P1, &[ELK, BEARS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            Player(P1).attacks_with(ELK),
            attacks(Player(P1), Player(P0)),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), Player(P2)),
            stack(1),
            Resolve,
            Player(P1).has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Attackers of your planeswalker attacked nobody, so their player draws")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[COMMANDO, WALKER])
        .battlefield(P1, &[ELK, BEARS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.attacks_with(ELK),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            THEM.attacks_with(BEARS),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            stack(1),
            Resolve,
            THEM.has(Zone::Hand, ISLAND, 1),
        ]),
];

/// The Elk keeps the declaration open, so that it is asked.
pub(super) const HUNGER: &[Scenario] = &[
    Scenario::new("Galactus must attack the opponent with the most life")
        .seats(3)
        .life(P1, 25)
        .battlefield(P0, &[GALACTUS, ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Both attackers and no end of the declaration.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(GALACTUS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(13),
            Player(P2).life(20),
        ]),
    Scenario::new("Galactus may stay home beside the Silver Surfer")
        .interaction(&[SURFER])
        .battlefield(P0, &[GALACTUS, SURFER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 3),
            ME.done_attacking(),
        ]),
];

/// Two counters cost two mana, and the creature with none costs nothing.
pub(super) const TAXED_BY_COUNTERS: &[Scenario] = &[
    Scenario::new("A creature with two counters attacks Nils's controller for two mana")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[NILS])
        .battlefield(P1, &[ELK, ISLAND, ISLAND])
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)],
        )
        .actions(&[
            THEM.attacks_with(BEARS),
            THEM.attacks_with(ELK),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.tapped(ISLAND, 2),
            THEM.attacking(BEARS, 1),
            THEM.attacking(ELK, 1),
        ]),
    Scenario::new("A creature whose counters cannot be paid for stays home from Nils")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[NILS])
        .battlefield(P1, &[ELK, ISLAND])
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)],
        )
        .actions(&[
            // The creature with no counter, and the end of the declaration.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(ELK),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.tapped(ISLAND, 0),
        ]),
];

/// The creature that Silver Surfer's ability named must attack the player it damaged, that turn
/// being over, until the end of its controller's next turn.
pub(super) const HERALD: &[Scenario] =
    &[
        Scenario::new("A creature attacks the player Silver Surfer damaged in the next turn too")
            .battlefield(P0, &[SURFER, ELK])
            .library(P0, &FIVE_ISLANDS)
            .library(P1, &FIVE_ISLANDS)
            .actions(&[
                ME.attacks_with(SURFER),
                ME.done_attacking(),
                ME.targets(ELK),
                Resolve,
                THEM.life(16),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                // The Elk and the Surfer, and no end of the declaration.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(ELK),
                ME.done_attacking(),
                advance_to(5, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 3),
                ME.done_attacking(),
            ]),
    ];
