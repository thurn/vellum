//! Solving a Case and paying for one with mana of any color, being dealt a large amount of damage
//! at one time, and an ability that asks which creatures attacked this combat.
//!
//! A Case is solved once ([CR 720.3b]), so "whenever you solve a Case" triggers once for each.
//! Damage that several sources deal at once is one event ([CR 603.2c]). An intervening "if" is
//! asked again as the ability resolves ([CR 603.4]), also of a source that has left since.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 720.3b]: https://yawgatog.com/resources/magic-rules/#R7203b

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AUDITOR: &str = names::CASE_FILE_AUDITOR;
const CASE: &str = names::CASE_OF_THE_CRIMSON_PULSE;
const BYSTANDER: &str = names::INNOCENT_BYSTANDER;
const TOLSIMIR: &str = names::TOLSIMIR_MIDNIGHTS_LIGHT;

const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const CLUE: &str = "Clue Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const SHOCK: &str = names::SHOCK;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;

/// Six cards, one of them an enchantment.
const SIX: &[&str] = &[ANTHEM, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

/// "When this creature enters and whenever you solve a Case, look at the top six cards of your
/// library." With no cards in hand, its controller solves the Case at their end step.
pub const SOLVING_A_CASE: &[Scenario] = &[
    Scenario::new("Solving a Case triggers the ability of a permanent its controller has")
        .interaction(&[CASE, ANTHEM])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[AUDITOR, CASE])
        .library(P0, SIX)
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            stack(0),
            ME.has(Zone::Hand, ANTHEM, 1),
        ]),
    Scenario::new("Two Cases solved in one end step trigger it twice")
        .interaction(&[CASE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[AUDITOR, CASE, CASE])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(2),
            Resolve,
            // The other Case's ability is still on the stack under the one this triggered.
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            stack(1),
        ]),
    Scenario::new("An opponent solving their Case doesn't trigger it")
        .interaction(&[CASE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AUDITOR])
        .battlefield(P1, &[CASE])
        .actions(&[advance_to(2, TurnStep::End), stack(1), Resolve, stack(0)]),
];

/// "You may spend mana as though it were mana of any color to cast Case spells."
pub const ANY_COLOR_FOR_CASES: &[Scenario] =
    &[Scenario::new("White mana pays for a red Case spell")
        .interaction(&[CASE])
        .battlefield(P0, &[AUDITOR, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[CASE])
        .actions(&[
            ME.casts(CASE),
            Resolve,
            ME.tapped(PLAINS, 3),
            ME.controls(CASE, 1),
        ])];

/// "Whenever this creature is dealt 3 or more damage, investigate."
pub const DEALT_THREE_OR_MORE: &[Scenario] = &[
    // CR 704.3: state-based actions are checked after the damage is dealt, so it dies later.
    Scenario::new("Three lethal damage from one spell triggers it")
        .interaction(&[BOLT])
        .battlefield(P0, &[BYSTANDER, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BYSTANDER),
            Resolve,
            ME.has(Zone::Graveyard, BYSTANDER, 1),
            stack(1),
            Resolve,
            ME.controls(CLUE, 1),
        ]),
    Scenario::new("Damage that adds up to three at different times is not enough")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(BYSTANDER).counters(CounterKind::PlusOne, 4)],
        )
        .hand(P0, &[SHOCK, SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BYSTANDER),
            Resolve,
            stack(0),
            ME.casts(SHOCK),
            ME.targets(BYSTANDER),
            Resolve,
            stack(0),
            ME.controls(BYSTANDER, 1),
            ME.controls(CLUE, 0),
        ]),
    Scenario::new("Three damage to another creature doesn't trigger it")
        .interaction(&[BOLT])
        .battlefield(P0, &[BYSTANDER, BEARS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
    Scenario::new("The Clue it made is sacrificed for {2} to draw a card")
        .interaction(&[BOLT])
        .battlefield(P0, &[BYSTANDER, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BYSTANDER),
            Resolve,
            Resolve,
            ME.activates(CLUE, 0),
            ME.tapped(FOREST, 2),
            ME.controls(CLUE, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            THEM.has(Zone::Hand, ISLAND, 0),
        ]),
    // CR 510.2: combat damage is dealt simultaneously.
    Scenario::new("The combat damage of two blockers counts together")
        .battlefield(P0, &[BYSTANDER])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BYSTANDER),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, SAMBAR),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BYSTANDER, 1),
            ME.controls(CLUE, 1),
        ]),
    Scenario::new("Noncombat damage from two creatures at once counts together")
        .interaction(&[names::ALLIES_AT_LAST])
        .battlefield(P0, &[BEARS, SAMBAR, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BYSTANDER])
        .hand(P0, &[names::ALLIES_AT_LAST])
        .actions(&[
            ME.casts(names::ALLIES_AT_LAST),
            ME.target_count(2),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(CLUE, 1),
        ]),
];

/// "Whenever a Wolf you control attacks, if Tolsimir attacked this combat, target creature an
/// opponent controls blocks that Wolf this combat if able."
pub const ATTACKED_THIS_COMBAT: &[Scenario] = &[
    Scenario::new("Attacking beside a Wolf makes a creature block the Wolf")
        .life(P1, 10)
        .battlefield(P0, &[TOLSIMIR, WOLF])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOLSIMIR),
            ME.attacks_with(WOLF),
            stack(1),
            Resolve,
            // Blocking the Wolf is the one legal declaration, so the defending player is not asked.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.life(7),
            ME.life(23),
        ]),
    // CR 704.5j: the legend rule would leave one of two Wolves, but both would have entered.
    Scenario::new("One Wolf enters with it")
        .interaction(&[names::SOUL_WARDEN])
        .battlefield(P0, &[FOREST, FOREST, FOREST, PLAINS, PLAINS])
        .battlefield(P1, &[names::SOUL_WARDEN])
        .hand(P0, &[TOLSIMIR])
        .actions(&[
            ME.casts(TOLSIMIR),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.controls("Voja Fenstalker", 1),
            THEM.life(22),
        ]),
    Scenario::new("A Wolf that attacks without it makes nothing block")
        .battlefield(P0, &[TOLSIMIR, WOLF])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ME.done_attacking(),
            stack(0),
        ]),
    Scenario::new("An attack in an earlier combat of the turn doesn't count")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[TOLSIMIR, WOLF, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .permanents(P1, &[Permanent::new(SAMBAR).tapped()])
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOLSIMIR),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ME.done_attacking(),
            stack(0),
        ]),
    // CR 603.4 and CR 608.2h: the condition is asked again, of the creature as it last existed.
    Scenario::new("The Wolf is still blocked after the creature that attacked beside it has died")
        .interaction(&[BOLT])
        .battlefield(P0, &[TOLSIMIR, WOLF])
        .battlefield(P1, &[SAMBAR, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(TOLSIMIR),
            ME.attacks_with(WOLF),
            stack(1),
            THEM.casts(BOLT),
            THEM.targets(TOLSIMIR),
            Resolve,
            ME.has(Zone::Graveyard, TOLSIMIR, 1),
            // No player has anything left to do, so the ability resolves without a pause.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.life(20),
        ]),
];

/// The scenarios by the card that has the effect, for [`super::MODULES`].
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AUDITOR, SOLVING_A_CASE),
    (AUDITOR, ANY_COLOR_FOR_CASES),
    (BYSTANDER, DEALT_THREE_OR_MORE),
    (TOLSIMIR, ATTACKED_THIS_COMBAT),
];
