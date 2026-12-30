//! Whom creatures attack when an ability has a say in it: an opponent chosen at random, the last
//! chosen player, a targeted opponent, whoever has not been attacked yet this turn, and anyone at
//! all ([CR 508.1c], [CR 508.1d]). Three seats tell the opponents apart.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BLOODTHIRSTER: &str = names::BLOODTHIRSTER;
const RAMPAGER: &str = names::KNIGHT_RAMPAGER;
const RAVENER: &str = names::RAVENER;
const SEEKER: &str = names::SEEKER_OF_SLAANESH;
const STALKER: &str = names::TRIARCH_STALKER;

/// A 2/2, a 2/1 and a 3/3.
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const GIANT: &str = names::HILL_GIANT;
const WALKER: &str = props::PLANESWALKER.card;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase." {2}{R}{R}.
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// "Creatures can't attack you unless their controller pays {2} for each creature they control
/// that's attacking you."
const TAX: &str = names::PROPAGANDA;
const MURDER: &str = names::MURDER;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const THIRD: Player = Player(P2);

/// `attacker` sends the creature it has just declared at `defender`.
const fn at(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// "Untap it. After this phase, there is an additional combat phase." and "This creature can't
/// attack a player it has already attacked this turn."
const REPEATS: &[Scenario] = &[
    Scenario::new("Bloodthirster untaps itself alone and attacks the other opponent next")
        .seats(3)
        .battlefield(P0, &[BLOODTHIRSTER, BEARS])
        .actions(&[
            ME.attacks_with(BLOODTHIRSTER),
            at(ME, THEM),
            ME.attacks_with(BEARS),
            at(ME, THEM),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.tapped(BLOODTHIRSTER, 0),
            ME.tapped(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Only the third player is left to attack.
            ME.attacks_with(BLOODTHIRSTER),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(12),
            THIRD.life(14),
        ]),
    Scenario::new("Bloodthirster can't attack its one opponent twice in a turn")
        .battlefield(P0, &[BLOODTHIRSTER])
        .actions(&[
            ME.attacks_with(BLOODTHIRSTER),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.tapped(BLOODTHIRSTER, 0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.tapped(BLOODTHIRSTER, 0),
        ]),
];

/// "Choose an opponent at random. This creature attacks that player this combat if able." and "it
/// deals 4 damage to target opponent chosen at random."
const RANDOM_OPPONENT: &[Scenario] = &[
    Scenario::new("Knight Rampager must attack the opponent chosen")
        .battlefield(P0, &[RAMPAGER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            // It must attack, so nothing asks its controller what attacks.
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    // The requirement is to attack the player, not a planeswalker they control.
    Scenario::new("Knight Rampager attacks the player rather than their planeswalker")
        .battlefield(P0, &[RAMPAGER])
        .battlefield(P1, &[WALKER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            THEM.has_loyalty(WALKER, 3),
        ]),
    Scenario::new("a tapped Knight Rampager doesn't have to attack")
        .permanents(P0, &[Permanent::new(RAMPAGER).tapped()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Knight Rampager deals 4 damage to an opponent as it dies")
        .interaction(&[MURDER])
        .battlefield(P0, &[RAMPAGER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            // The target was drawn at random as the trigger was put on the stack.
            stack(1),
            Resolve,
            THEM.life(16),
            ME.life(20),
        ]),
];

/// "Target creature attacks target opponent this turn if able.", and the counters and the card
/// that ravenous gives.
const TARGETED: &[Scenario] = &[
    Scenario::new("Ravener makes an opponent's creature attack another opponent")
        .seats(3)
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[FOREST, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[RAVENER])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(RAVENER),
            ME.x(1),
            Resolve,
            ME.pt(RAVENER, 1, 1),
            ME.targets(BEARS),
            ME.targets_player(THIRD),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THIRD.life(18),
        ]),
    // A player's creatures can't attack that player.
    Scenario::new("Ravener asks nothing of a creature told to attack its own controller")
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[FOREST, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[RAVENER])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(RAVENER),
            ME.x(1),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    Scenario::new("Ravener cast with X of 5 draws a card")
        .permanents(P0, &[Permanent::new(FOREST); 6])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[RAVENER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(RAVENER),
            ME.x(5),
            Resolve,
            ME.pt(RAVENER, 5, 5),
            Action::order_trigger(P0, RAVENER, 2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Ravener cast with X of 4 draws nothing")
        .permanents(P0, &[Permanent::new(FOREST); 5])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[RAVENER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(RAVENER),
            ME.x(4),
            Resolve,
            ME.pt(RAVENER, 4, 4),
            stack(1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "Each opponent must attack with at least one creature each combat if able."
const ANY_ATTACKER: &[Scenario] = &[
    Scenario::new("Seeker of Slaanesh makes an opponent attack with one creature of their choice")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SEEKER])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            THEM.attacks_with(GIANT),
            // The other creature may stay home.
            THEM.done_attacking(),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(17),
            THEM.tapped(BEARS, 0),
        ]),
    Scenario::new("an attack on another player obeys Seeker of Slaanesh")
        .seats(3)
        .at(2, P1, TurnStep::BeginningOfCombat)
        .permanents(P0, &[Permanent::new(SEEKER).tapped()])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            THEM.attacks_with(BEARS),
            at(THEM, THIRD),
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THIRD.life(18),
        ]),
    Scenario::new("a tapped creature doesn't have to attack for Seeker of Slaanesh")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SEEKER])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .actions(&[advance_to(2, TurnStep::PostcombatMain), ME.life(20)]),
    // Ruling: "If there's a cost associated with having a creature attack, its controller isn't
    // forced to pay that cost".
    Scenario::new("nobody has to pay to attack for Seeker of Slaanesh")
        .interaction(&[TAX])
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SEEKER, TAX])
        .battlefield(P1, &[BEARS, ISLAND, ISLAND])
        .actions(&[
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    Scenario::new("Seeker of Slaanesh asks nothing of its own controller")
        .battlefield(P0, &[SEEKER, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

/// "Creatures attacking the last chosen player have menace."
const LAST_CHOSEN: &[Scenario] = &[
    Scenario::new("Triarch Stalker gives menace against the chosen player alone")
        .seats(3)
        .battlefield(P0, &[STALKER, BEARS, ELK])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_player(THEM),
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.attacks_with(ELK),
            at(ME, THIRD),
            ME.done_attacking(),
            // One creature can't block the Bears alone, so only the third player is asked.
            THIRD.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            THIRD.life(20),
        ]),
    Scenario::new("Triarch Stalker's next choice replaces the one before")
        .interaction(&[ASSAULT])
        .seats(3)
        .battlefield(
            P0,
            &[STALKER, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[GIANT])
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_player(THEM),
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_player(THIRD),
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.done_attacking(),
            // Without menace the Giant can block.
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Triarch Stalker gives menace to an attacker its controller doesn't control")
        .seats(3)
        .battlefield(P0, &[STALKER])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[GIANT, BEARS])
        .library(P1, &[ISLAND])
        .library(P2, &[ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_player(THEM),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.attacks_with(BEARS),
            at(THIRD, THEM),
            THIRD.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("creatures attacking the chosen player's planeswalker don't get menace")
        .battlefield(P0, &[STALKER, BEARS])
        .battlefield(P1, &[WALKER, GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            // With one opponent the choice is made without asking.
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has_loyalty(WALKER, 3),
            ME.controls(BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BLOODTHIRSTER, REPEATS),
    (RAMPAGER, RANDOM_OPPONENT),
    (RAVENER, TARGETED),
    (SEEKER, ANY_ATTACKER),
    (STALKER, LAST_CHOSEN),
];
