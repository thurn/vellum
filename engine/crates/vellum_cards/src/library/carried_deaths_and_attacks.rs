//! Delayed abilities about one carried object: "when that creature dies this turn"
//! ([`vellum_card::Trigger::carried_dies_this_turn`]), which acts on the player who controlled it
//! as it died, and "return it to the battlefield under your control tapped and attacking at the
//! beginning of the declare attackers step on your next turn".

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BURN_AWAY: &str = names::BURN_AWAY;
/// A 5/9, which lives through 6 damage.
const TOWERSHELL: &str = names::MEANDERING_TOWERSHELL;
/// A 3/3.
const GIANT: &str = names::HILL_GIANT;
/// "Destroy target creature."
const MURDER: &str = names::MURDER;
const TREASON: &str = names::ACT_OF_TREASON;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
/// "When this creature enters, choose target face-up exiled card. Its owner shuffles it into their
/// library."
const RIFTSWEEPER: &str = names::RIFTSWEEPER;
/// "Raid — This creature enters with a +1/+1 counter on it if you attacked this turn." A 2/1.
const ASPIRANT: &str = names::WAR_NAME_ASPIRANT;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const WALKER: &str = props::PLANESWALKER.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Mana for each spell of this module and a graveyard for each player.
const BURNING: Scenario = Scenario::setup()
    .permanents(P0, &[Permanent::new(MOUNTAIN); 10])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, PLAINS])
    .graveyard(P0, &[FOREST])
    .graveyard(P1, &[FOREST, ISLAND])
    .library(P0, &[MOUNTAIN; 3])
    .library(P1, &[MOUNTAIN; 3]);

/// "Burn Away deals 6 damage to target creature. When that creature dies this turn, exile its
/// controller's graveyard." The death may have any cause
/// ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)), and the ability looks back to
/// who controlled the creature
/// ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)).
const EXILES_ITS_CONTROLLERS_GRAVEYARD: &[Scenario] = &[
    BURNING
        .titled("Burn Away exiles the dead creature with the rest of its controller's graveyard")
        .hand(P0, &[BURN_AWAY])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(BURN_AWAY),
            Resolve,
            stack(1),
            THEM.has_cards(Zone::Graveyard, 3),
            Resolve,
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.has(Zone::Exile, GIANT, 1),
            THEM.has_cards(Zone::Exile, 3),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
    BURNING
        .titled("a creature that survives Burn Away and is destroyed later that turn still counts")
        .interaction(&[TOWERSHELL, MURDER])
        .hand(P0, &[BURN_AWAY, MURDER])
        .battlefield(P1, &[TOWERSHELL])
        .actions(&[
            ME.casts(BURN_AWAY),
            Resolve,
            stack(0),
            THEM.has_cards(Zone::Graveyard, 2),
            ME.casts(MURDER),
            Resolve,
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.has_cards(Zone::Exile, 3),
        ]),
    BURNING
        .titled("each of two Burn Aways on one creature triggers as it dies")
        .interaction(&[TOWERSHELL])
        .hand(P0, &[BURN_AWAY, BURN_AWAY])
        .battlefield(P1, &[TOWERSHELL])
        .actions(&[
            ME.casts(BURN_AWAY),
            Resolve,
            ME.casts(BURN_AWAY),
            Resolve,
            stack(2),
            Resolve,
            THEM.has_cards(Zone::Graveyard, 0),
            Resolve,
            THEM.has_cards(Zone::Exile, 3),
            ME.has_cards(Zone::Graveyard, 3),
        ]),
    BURNING
        .titled("a creature that left and returned is not the one Burn Away damaged")
        .interaction(&[TOWERSHELL, CLOUDSHIFT, MURDER])
        .hand(P0, &[BURN_AWAY, CLOUDSHIFT, MURDER])
        .battlefield(P0, &[TOWERSHELL, SWAMP, SWAMP, SWAMP, PLAINS])
        .actions(&[
            ME.casts(BURN_AWAY),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, TOWERSHELL, 1),
            ME.has_cards(Zone::Graveyard, 5),
        ]),
    BURNING
        .titled("a stolen creature's last controller loses their graveyard, not its owner")
        .interaction(&[TREASON])
        .hand(P0, &[TREASON, BURN_AWAY])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.casts(BURN_AWAY),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Exile, 3),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.has_cards(Zone::Graveyard, 3),
        ]),
    BURNING
        .titled("the graveyard of a dead token's controller is exiled")
        .interaction(&[ALARM])
        .hand(P0, &[BURN_AWAY])
        .hand(P1, &[ALARM])
        .battlefield(P1, &[PLAINS, PLAINS])
        .actions(&[
            THEM.casts(ALARM),
            ME.casts(BURN_AWAY),
            Resolve,
            THEM.controls(SOLDIER, 1),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.has_cards(Zone::Exile, 3),
        ]),
    BURNING
        .titled("a creature that dies on a later turn no longer triggers Burn Away's ability")
        .interaction(&[TOWERSHELL, MURDER])
        .hand(P0, &[BURN_AWAY, MURDER])
        .battlefield(P1, &[TOWERSHELL])
        .actions(&[
            ME.casts(BURN_AWAY),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(MURDER),
            stack(0),
            THEM.has_cards(Zone::Graveyard, 3),
        ]),
];

/// Cards to draw for each player over the turns the Towershell waits in exile.
const MEANDERING: Scenario = Scenario::setup()
    .library(P0, &[MOUNTAIN; 6])
    .library(P1, &[MOUNTAIN; 6]);

/// "Whenever this creature attacks, exile it. Return it to the battlefield under your control
/// tapped and attacking at the beginning of the declare attackers step on your next turn." It was
/// never declared as an attacker as it returns
/// ([CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)).
const RETURNS_ATTACKING: &[Scenario] = &[
    MEANDERING
        .titled("Meandering Towershell returns attacking on its controller's next turn")
        .battlefield(P0, &[TOWERSHELL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, TOWERSHELL, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            advance_to(2, TurnStep::End),
            ME.has(Zone::Exile, TOWERSHELL, 1),
            advance_to(3, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            // Its own ability does not trigger again.
            stack(0),
            ME.attacking(TOWERSHELL, 1),
            ME.tapped(TOWERSHELL, 1),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.controls(TOWERSHELL, 1),
        ]),
    MEANDERING
        .titled("raid sees the attack that exiled Meandering Towershell")
        .interaction(&[ASPIRANT])
        .battlefield(P0, &[TOWERSHELL, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASPIRANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASPIRANT),
            Resolve,
            ME.pt(ASPIRANT, 3, 2),
        ]),
    MEANDERING
        .titled("raid does not see Meandering Towershell return attacking")
        .interaction(&[ASPIRANT])
        .battlefield(P0, &[TOWERSHELL, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASPIRANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            Resolve,
            advance_to(3, TurnStep::DeclareAttackers),
            Resolve,
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.casts(ASPIRANT),
            Resolve,
            ME.pt(ASPIRANT, 2, 1),
        ]),
    MEANDERING
        .titled("another combat of the same turn does not return Meandering Towershell")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[TOWERSHELL, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            ME.done_attacking(),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            stack(0),
            ME.has(Zone::Exile, TOWERSHELL, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    MEANDERING
        .titled("an extra turn is the next turn on which Meandering Towershell returns")
        .interaction(&[names::TIME_WALK])
        .battlefield(P0, &[TOWERSHELL, ISLAND, ISLAND])
        .hand(P0, &[names::TIME_WALK])
        .actions(&[
            ME.casts(names::TIME_WALK),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            Resolve,
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.attacking(TOWERSHELL, 1),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
    MEANDERING
        .titled("a stolen Meandering Towershell returns to the player who attacked with it")
        .interaction(&[TREASON])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[TOWERSHELL])
        .hand(P0, &[TREASON])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            Resolve,
            THEM.has(Zone::Exile, TOWERSHELL, 1),
            advance_to(3, TurnStep::DeclareAttackers),
            Resolve,
            ME.controls(TOWERSHELL, 1),
            ME.attacking(TOWERSHELL, 1),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
    MEANDERING
        .titled("a Meandering Towershell that has left exile does not return")
        .interaction(&[RIFTSWEEPER])
        .battlefield(P0, &[TOWERSHELL, FOREST, FOREST])
        .hand(P0, &[RIFTSWEEPER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(RIFTSWEEPER),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, TOWERSHELL, 0),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.controls(TOWERSHELL, 0),
        ]),
    MEANDERING
        .titled("a Meandering Towershell that died before it was exiled does not return")
        .interaction(&[MURDER])
        .battlefield(P0, &[TOWERSHELL, GIANT])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(TOWERSHELL),
            ME.done_attacking(),
            THEM.casts(MURDER),
            THEM.targets(TOWERSHELL),
            Resolve,
            ME.has(Zone::Graveyard, TOWERSHELL, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            stack(0),
            ME.has(Zone::Graveyard, TOWERSHELL, 1),
        ]),
    MEANDERING
        .titled("Meandering Towershell may attack a planeswalker as it returns")
        .battlefield(P0, &[TOWERSHELL])
        .battlefield(P1, &[WALKER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOWERSHELL),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            Resolve,
            advance_to(3, TurnStep::DeclareAttackers),
            Resolve,
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(WALKER, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BURN_AWAY, EXILES_ITS_CONTROLLERS_GRAVEYARD),
    (TOWERSHELL, RETURNS_ATTACKING),
];
