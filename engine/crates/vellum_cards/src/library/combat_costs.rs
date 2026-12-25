//! Costs to attack a player or their planeswalkers, and costs to block ([CR 508.1h],
//! [CR 509.1d]).
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const ANGEL: &str = names::ARCHANGEL_OF_TITHES;
const GROUND: &str = props::VANILLA.card;
const WALKER: &str = props::PLANESWALKER.card;
const PLAINS: &str = names::PLAINS;

const TO_ATTACKERS: [Action; 2] = [advance_to(1, TurnStep::BeginningOfCombat), ME.passes()];

/// The untapped Angel could block, and doesn't.
const NO_BLOCK: [Action; 2] = [ME.passes(), THEM.answers(DecisionKind::Blocker, Pick::Done)];

/// Each creature that attacks the Angel's controller or their planeswalker is paid for.
pub const TITHES: &[Scenario] = &[
    Scenario::new(
        "attacking Archangel of Tithes's controller and their planeswalker costs {1} each",
    )
    .battlefield(P0, &[GROUND, GROUND, PLAINS, PLAINS])
    .battlefield(P1, &[ANGEL, WALKER])
    .actions(&[
        TO_ATTACKERS[0],
        TO_ATTACKERS[1],
        ME.attacks_with(GROUND),
        ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
        ME.attacks_with(GROUND),
        ME.chooses(DecisionKind::AttackTarget, WALKER),
        advance_to(1, TurnStep::DeclareAttackers),
        ME.tapped(PLAINS, 2),
        NO_BLOCK[0],
        NO_BLOCK[1],
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
        THEM.has_loyalty(WALKER, 1),
    ]),
    Scenario::new("with one land a creature attacks a planeswalker past Archangel of Tithes alone")
        .battlefield(P0, &[GROUND, GROUND, PLAINS])
        .battlefield(P1, &[ANGEL, WALKER])
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            // Done and one of the two interchangeable creatures.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(GROUND),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            // {2} for two is more than one land makes: only Done is left.
            advance_to(1, TurnStep::DeclareAttackers),
            ME.attacking(GROUND, 1),
            ME.tapped(PLAINS, 1),
            NO_BLOCK[0],
            NO_BLOCK[1],
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("with no mana no creature attacks past Archangel of Tithes")
        .battlefield(P0, &[GROUND])
        .battlefield(P1, &[ANGEL, WALKER])
        .actions(&[
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(GROUND, 0),
            THEM.life(20),
        ]),
    // Propaganda's {2} is for creatures attacking the player alone.
    Scenario::new(
        "with Propaganda too, Archangel of Tithes's planeswalker costs {1} and its player {3}",
    )
    .interaction(&[names::PROPAGANDA])
    .battlefield(P0, &[GROUND, PLAINS, PLAINS])
    .battlefield(P1, &[ANGEL, names::PROPAGANDA, WALKER])
    .actions(&[
        TO_ATTACKERS[0],
        TO_ATTACKERS[1],
        // Two lands don't pay {3}, so only the planeswalker is left to attack.
        ME.attacks_with(GROUND),
        advance_to(1, TurnStep::DeclareAttackers),
        ME.tapped(PLAINS, 1),
        NO_BLOCK[0],
        NO_BLOCK[1],
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(20),
        THEM.has_loyalty(WALKER, 1),
    ]),
    Scenario::new("two Archangels of Tithes cost {2} for one attacker")
        .battlefield(P0, &[GROUND, PLAINS, PLAINS])
        .battlefield(P1, &[ANGEL, ANGEL])
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.tapped(PLAINS, 2),
            NO_BLOCK[0],
            NO_BLOCK[1],
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
];

/// See CR 802.3a: each player's Angel counts for that player alone.
pub const ANOTHER_PLAYER: &[Scenario] =
    &[
        Scenario::new("a creature attacks a player without Archangel of Tithes free")
            .seats(3)
            .format(GameFormat::Commander)
            .command_zone(P0, &[props::FLIER.card])
            .command_zone(P1, &[props::FLIER.card])
            .command_zone(P2, &[props::FLIER.card])
            .library(P0, &[PLAINS, PLAINS])
            .library(P1, &[PLAINS, PLAINS])
            .library(P2, &[PLAINS, PLAINS])
            .battlefield(P0, &[GROUND])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                TO_ATTACKERS[0],
                TO_ATTACKERS[1],
                // The Angel's controller can't be paid for, so the other player is attacked unasked.
                ME.attacks_with(GROUND),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(40),
                Player(P2).life(38),
            ]),
    ];

const ANGEL_ATTACKS: Scenario = Scenario::setup().battlefield(P0, &[ANGEL]);

/// "Creatures can't block unless their controller pays {1} for each of those creatures."
pub const BLOCKERS_PAY: &[Scenario] = &[
    Scenario::new("a creature blocks beside an attacking Archangel of Tithes for {1}")
        .battlefield(P0, &[ANGEL, GROUND])
        .battlefield(P1, &[GROUND, GROUND, PLAINS])
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            ME.attacks_with(ANGEL),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.passes(),
            // Done and one of the two interchangeable creatures, though one land pays for one.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, GROUND),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.tapped(PLAINS, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.controls(GROUND, 0),
            THEM.controls(GROUND, 1),
        ]),
    Scenario::new("a player who can't pay for a blocker is not asked beside Archangel of Tithes")
        .battlefield(P0, &[ANGEL, GROUND])
        .battlefield(P1, &[GROUND])
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            ME.attacks_with(ANGEL),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            THEM.controls(GROUND, 1),
        ]),
    // Blocking taps nothing, so Gold Myr pays for its own block (see CR 509.1a).
    Scenario::new("Gold Myr taps to pay for its own block")
        .interaction(&[names::GOLD_MYR])
        .battlefield(P0, &[ANGEL, GROUND])
        .battlefield(P1, &[names::GOLD_MYR])
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            ME.attacks_with(ANGEL),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, names::GOLD_MYR),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.tapped(names::GOLD_MYR, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            THEM.controls(names::GOLD_MYR, 0),
        ]),
    Scenario::new("blocking costs nothing while Archangel of Tithes stays home")
        .battlefield(P0, &[ANGEL, GROUND])
        .battlefield(P1, &[GROUND])
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(GROUND, 0),
        ]),
    // CR 509.1c: "that player is not required to pay that cost". Lure makes every creature
    // block the one it enchants.
    ANGEL_ATTACKS
        .titled("a creature Lure would make block may stay out beside Archangel of Tithes")
        .interaction(&[names::LURE])
        .hand(P0, &[names::LURE])
        .battlefield(
            P0,
            &[ANGEL, GROUND, names::FOREST, names::FOREST, names::FOREST],
        )
        .battlefield(P1, &[GROUND, PLAINS])
        .actions(&[
            ME.casts(names::LURE),
            ME.targets(ANGEL),
            Resolve,
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            ME.attacks_with(GROUND),
            ME.attacks_with(ANGEL),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.passes(),
            // Done and the creature.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            THEM.tapped(PLAINS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANGEL, TITHES),
    (ANGEL, ANOTHER_PLAYER),
    (ANGEL, BLOCKERS_PAY),
];
