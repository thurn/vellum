//! Whom creatures may attack and what that costs, told apart by seat and by planeswalker: only the
//! nearest opponent in a chosen direction ([`vellum_card::Governed::AttackNearest`]), a cost to
//! attack a player's planeswalkers alone ([`vellum_card::Governed::WalkerAttackTax`]), one player
//! an effect names ([`vellum_card::Governed::AttackPlayer`]), and the creature an Equipment or an
//! Aura is attached to, which can't attack that permanent's controller or be sacrificed
//! ([CR 508.1c], [CR 508.1h]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const TEYO: &str = names::TEYO_GEOMETRIC_TACTICIAN;
const OATHKEEPER: &str = names::ONAKKE_OATHKEEPER;
const SUIT: &str = names::ASSAULT_SUIT;
const GRASP: &str = names::SPECTRAL_GRASP;
const AID: &str = names::CALL_FOR_AID;
const CHAMPIONS: &str = names::CHAMPIONS_OF_MINAS_TIRITH;
const TRAPPER: &str = names::MIRKWOOD_TRAPPER;
const VEIL: &str = names::THE_CHAIN_VEIL;
const ARCHON: &str = names::BLAZING_ARCHON;
const BOMBARDMENT: &str = names::GOBLIN_BOMBARDMENT;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;

const BARRIER: &str = names::MYSTIC_BARRIER;

const LEFT: Pick = Pick::Number { n: 0 };
const RIGHT: Pick = Pick::Number { n: 1 };

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

const fn loyal(card: &'static str, loyalty: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::Loyalty, loyalty)
}

/// Three players, two of them with a creature, and Teyo for the first of them. The second player's
/// creature starts tapped, so that it can't block.
const TABLE: Scenario = Scenario::setup()
    .seats(3)
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .library(P2, &[PLAINS; 4])
    .permanents(P0, &[loyal(TEYO, 5)])
    .battlefield(P0, &[GROUND])
    .permanents(P1, &[Permanent::new(GROUND).tapped()]);

/// The nearest opponent is found from the seat of each attacking player, and another takes the place
/// of one who has left the game.
const NEAREST: &[Scenario] = &[
    TABLE
        .titled("Teyo's left sends each player's creature at the next player in turn order")
        .actions(&[
            ME.activates(TEYO, 2),
            Resolve,
            ME.answers(DecisionKind::Mode, LEFT),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // One player is left to attack, so the creature is asked nothing more.
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(18),
            Player(P2).life(20),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(GROUND),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(20),
            Player(P2).life(18),
        ]),
    TABLE
        .titled("Teyo's right sends each player's creature at the player before them")
        .actions(&[
            ME.activates(TEYO, 2),
            Resolve,
            ME.answers(DecisionKind::Mode, RIGHT),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(20),
            Player(P2).life(18),
        ]),
    TABLE
        .titled("the next player to the left takes the place of one who lost the game")
        .interaction(&[BOLT])
        .life(P1, 3)
        .hand(P0, &[BOLT])
        .battlefield(P0, &[GROUND, names::MOUNTAIN])
        .actions(&[
            ME.activates(TEYO, 2),
            Resolve,
            ME.answers(DecisionKind::Mode, LEFT),
            ME.casts(BOLT),
            ME.targets_player(Player(P1)),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P2).life(18),
        ]),
    // "If Teyo, Geometric Tactician's last ability and another similar effect disagree on which
    // direction three or more players may attack, players can't attack at all."
    TABLE
        .titled("two Teyos that disagree on the direction leave nobody to attack")
        .battlefield(P0, &[])
        .permanents(P1, &[loyal(TEYO, 5)])
        .battlefield(P1, &[GROUND])
        .actions(&[
            ME.activates(TEYO, 2),
            Resolve,
            ME.answers(DecisionKind::Mode, LEFT),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P1).activates(TEYO, 2),
            Resolve,
            Player(P1).answers(DecisionKind::Mode, RIGHT),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(20),
            Player(P2).life(20),
        ]),
    // "The last chosen direction" is the latest choice for that Teyo, for both of its effects.
    TABLE
        .titled("a second choice for the same Teyo turns its first effect around too")
        .interaction(&[VEIL])
        .battlefield(P0, &[GROUND, VEIL, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(TEYO, 2),
            Resolve,
            ME.answers(DecisionKind::Mode, LEFT),
            ME.activates(VEIL, 1),
            Resolve,
            ME.activates(TEYO, 2),
            Resolve,
            ME.answers(DecisionKind::Mode, RIGHT),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(20),
            Player(P2).life(18),
        ]),
];

/// Three players, each with a creature that can't block, and the first of them with lands to cast
/// Mystic Barrier.
const WALLED: Scenario = Scenario::setup()
    .seats(3)
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .library(P2, &[PLAINS; 4])
    .battlefield(P0, &[GROUND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
    .permanents(P1, &[Permanent::new(GROUND).tapped()]);

/// The direction chosen last for a permanent limits every player's attacks, from that player's own
/// seat, and nothing is limited before the first choice.
const BARRED: &[Scenario] = &[
    WALLED
        .titled("Mystic Barrier's left sends each player's creature at the next player")
        .hand(P0, &[BARRIER])
        .actions(&[
            ME.casts(BARRIER),
            Resolve,
            Resolve,
            ME.chooses_named("Left"),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // One player is left to attack, so the creature is asked nothing more.
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(18),
            Player(P2).life(20),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(GROUND),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(20),
            Player(P2).life(18),
        ]),
    WALLED
        .titled("Mystic Barrier's right sends a creature at the player before its controller")
        .hand(P0, &[BARRIER])
        .actions(&[
            ME.casts(BARRIER),
            Resolve,
            Resolve,
            ME.chooses_named("Right"),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(20),
            Player(P2).life(18),
        ]),
    WALLED
        .titled("Mystic Barrier limits nothing before its first choice")
        .battlefield(P0, &[GROUND, BARRIER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            attacks(ME, Player(P2)),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P2).life(18),
        ]),
    WALLED
        .titled("two Mystic Barriers with different directions let nobody attack")
        .battlefield(
            P0,
            &[
                GROUND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[BARRIER, BARRIER])
        .actions(&[
            ME.casts(BARRIER),
            Resolve,
            Resolve,
            ME.chooses_named("Left"),
            ME.casts(BARRIER),
            Resolve,
            Resolve,
            ME.chooses_named("Right"),
            // Nothing can attack, so no attackers are asked for.
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(20),
            Player(P2).life(20),
        ]),
];

const TAXED: Scenario = Scenario::setup()
    .permanents(P1, &[loyal(WALKER, 5)])
    .battlefield(P1, &[OATHKEEPER]);

/// Only a creature that attacks a planeswalker of the player who has the cost owes it.
const WALKER_TAX: &[Scenario] = &[
    TAXED
        .titled("of a mixed attack, only the creature at the planeswalker owes Onakke Oathkeeper")
        .battlefield(P0, &[GROUND, FLIER, PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.attacks_with(FLIER),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.tapped(PLAINS, 1),
        ]),
    TAXED
        .titled("two of Onakke Oathkeeper charge a creature at the planeswalker twice")
        .battlefield(P0, &[GROUND, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[OATHKEEPER, OATHKEEPER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.tapped(PLAINS, 2),
        ]),
    TAXED
        .titled("with no mana for Onakke Oathkeeper a creature can attack only the player")
        .battlefield(P0, &[GROUND])
        .permanents(P1, &[loyal(WALKER, 5), Permanent::new(OATHKEEPER).tapped()])
        .battlefield(P1, &[])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            THEM.has_loyalty(WALKER, 5),
        ]),
    // The player can't be attacked at all, so each attacker owes {1}, and with one land to pay with
    // the second can't join the first.
    TAXED
        .titled("where the player can't be attacked, each attacker pays Onakke Oathkeeper")
        .interaction(&[ARCHON])
        .battlefield(P0, &[GROUND, FLIER, PLAINS])
        .battlefield(P1, &[OATHKEEPER, ARCHON])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Done and the two creatures.
            ME.deciding(DecisionKind::Attacker, 3),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.attacking(GROUND, 1),
            ME.attacking(FLIER, 0),
            ME.tapped(PLAINS, 1),
        ]),
    // Juggernaut attacks each combat if able, but nobody has to pay for it to.
    TAXED
        .titled("a creature that must attack stays home where only a taxed planeswalker is left")
        .interaction(&[ARCHON, names::JUGGERNAUT])
        .battlefield(P0, &[names::JUGGERNAUT, PLAINS])
        .battlefield(P1, &[OATHKEEPER, ARCHON])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has_loyalty(WALKER, 5),
            ME.tapped(PLAINS, 0),
        ]),
];

/// The player with the Equipment lends the creature to an opponent, who can't attack them.
const LENT: Scenario = Scenario::setup()
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .permanents(P0, &[Permanent::new(GROUND).tapped()])
    .battlefield(P0, &[SUIT, PLAINS, PLAINS, PLAINS]);

const LENDING: &[Scenario] = &[
    LENT.titled("Assault Suit's creature attacks another player for the opponent who has it")
        .seats(3)
        .library(P2, &[PLAINS; 4])
        .permanents(P0, &[Permanent::new(GROUND).tapped(), loyal(WALKER, 5)])
        .actions(&[
            ME.activates(SUIT, 4),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            THEM.controls(GROUND, 1),
            THEM.tapped(GROUND, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Neither player 0 nor their planeswalker is offered.
            THEM.attacks_with(GROUND),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            Player(P2).life(16),
        ]),
    LENT.titled("Assault Suit keeps the creature from being sacrificed by whoever has it")
        .interaction(&[BOMBARDMENT])
        .battlefield(P1, &[BOMBARDMENT, FLIER])
        .actions(&[
            ME.activates(SUIT, 4),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            // The Flier is the one creature that can pay.
            THEM.activates(BOMBARDMENT, 0),
            THEM.targets_player(ME),
            Resolve,
            THEM.controls(GROUND, 1),
            THEM.controls(FLIER, 0),
            ME.life(19),
        ]),
    LENT.titled("Assault Suit's creature stays where its controller declines to lend it")
        .actions(&[
            ME.activates(SUIT, 4),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.controls(GROUND, 1),
            ME.tapped(GROUND, 1),
        ]),
];

/// An Aura says it of one creature, and of what that creature can block.
const GRASPED: &[Scenario] = &[Scenario::setup()
    .titled("Spectral Grasp's creature can neither block for its controller nor attack you")
    .hand(P0, &[GRASP])
    .library(P1, &[PLAINS; 2])
    .battlefield(P0, &[GROUND, PLAINS, PLAINS])
    .battlefield(P1, &[FLIER])
    .actions(&[
        ME.casts(GRASP),
        ME.targets(FLIER),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(GROUND),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
        // It can't attack player 0 either.
        advance_to(2, TurnStep::PostcombatMain),
        ME.life(20),
        THEM.tapped(FLIER, 0),
    ])];

const TAKEN: Scenario = Scenario::setup()
    .hand(P0, &[AID])
    .battlefield(P0, &[names::MOUNTAIN; 5])
    .battlefield(P1, &[GROUND]);

const TAKEN_CREATURES: &[Scenario] = &[
    TAKEN
        .titled("Call for Aid's creatures attack another player, not the one they were taken from")
        .seats(3)
        .actions(&[
            ME.casts(AID),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            Player(P2).life(18),
        ]),
    TAKEN
        .titled("Call for Aid leaves that player's planeswalker open to attack")
        .permanents(P1, &[loyal(WALKER, 5)])
        .actions(&[
            ME.casts(AID),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has_loyalty(WALKER, 3),
        ]),
    TAKEN
        .titled("Call for Aid's creatures can't be sacrificed, though your own can")
        .interaction(&[BOMBARDMENT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                BOMBARDMENT,
                FLIER,
            ],
        )
        .actions(&[
            ME.casts(AID),
            Resolve,
            ME.activates(BOMBARDMENT, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.controls(GROUND, 1),
            ME.controls(FLIER, 0),
        ]),
];

const CROWNED: Scenario = Scenario::setup()
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .hand(P0, &[CHAMPIONS])
    .battlefield(P0, &[PLAINS; 6])
    .battlefield(P1, &[GROUND, PLAINS, PLAINS, PLAINS]);

const PAID_OR_NOT: &[Scenario] = &[
    CROWNED
        .titled("a player who declines to pay Champions of Minas Tirith can't attack you")
        .actions(&[
            ME.casts(CHAMPIONS),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Resolve,
            THEM.no(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.tapped(PLAINS, 0),
        ]),
    // The one card they drew is their whole hand, so X is 1.
    CROWNED
        .titled("a player who pays for each card in hand attacks past Champions of Minas Tirith")
        .actions(&[
            ME.casts(CHAMPIONS),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Resolve,
            THEM.yes(),
            THEM.tapped(PLAINS, 1),
            THEM.attacks_with(GROUND),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(GROUND, 1),
        ]),
];

const TRAPPED: Scenario = Scenario::setup()
    .seats(3)
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .library(P2, &[PLAINS; 4])
    .permanents(P0, &[Permanent::new(TRAPPER).tapped()])
    .battlefield(P1, &[GROUND]);

const PLAYERS_ATTACK: &[Scenario] = &[
    TRAPPED
        .titled("Mirkwood Trapper shrinks a creature of the player who attacks you")
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            attacks(THEM, ME),
            advance_to(2, TurnStep::DeclareAttackers),
            Resolve,
            THEM.pt(GROUND, 0, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    TRAPPED
        .titled("Mirkwood Trapper has a player who attacks somebody else grow an attacker")
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            attacks(THEM, Player(P2)),
            advance_to(2, TurnStep::DeclareAttackers),
            Resolve,
            THEM.pt(GROUND, 4, 1),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P2).life(16),
        ]),
    // "If a player is attacking a planeswalker you control ... but not attacking you, Mirkwood
    // Trapper's last ability will still trigger."
    TRAPPED
        .titled("Mirkwood Trapper grows an attacker of your planeswalker")
        .permanents(P0, &[Permanent::new(TRAPPER).tapped(), loyal(WALKER, 5)])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::DeclareAttackers),
            Resolve,
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(WALKER, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEYO, NEAREST),
    (BARRIER, BARRED),
    (OATHKEEPER, WALKER_TAX),
    (SUIT, LENDING),
    (GRASP, GRASPED),
    (AID, TAKEN_CREATURES),
    (CHAMPIONS, PAID_OR_NOT),
    (TRAPPER, PLAYERS_ATTACK),
];
