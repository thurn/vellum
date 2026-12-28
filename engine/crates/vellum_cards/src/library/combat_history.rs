//! What happened earlier in the turn or the combat, or is removed as damage is dealt: a creature
//! "that attacked or blocked this turn" ([`vellum_card::Filter::BlockedThisTurn`]), a card "that
//! wasn't put there this combat" ([`vellum_card::Filter::PutIntoGraveyardThisCombat`]) and
//! "whenever one or more loyalty counters are removed"
//! ([`vellum_card::TriggerEvent::CountersRemoved`]).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::{names, props};

mod last_combats;

const TRIUMPH: &str = names::GIDEONS_TRIUMPH;
const STORREV: &str = names::STORREV_DEVKARIN_LICH;
const CHANDRA: &str = names::CHANDRA_FIRE_ARTISAN;

const GIDEON: &str = names::GIDEON_ALLY_OF_ZENDIKAR;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// "Sacrifice this creature: Remove all counters from target permanent."
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
/// "Destroy target permanent."
const VINDICATE: &str = names::VINDICATE;

/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1.
const ELK: &str = props::VANILLA.card;
/// A 3/3.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;

const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// "Target opponent sacrifices a creature of their choice that attacked or blocked this turn. If
/// you control a Gideon planeswalker, that player sacrifices two of those creatures of their choice
/// instead."
pub const ATTACKED_OR_BLOCKED: &[Scenario] = &[
    Scenario::new("Gideon's Triumph takes a creature that blocked, once combat is over")
        .battlefield(P0, &[BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[WOLF, ELK])
        .hand(P0, &[TRIUMPH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(TRIUMPH),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
            THEM.controls(ELK, 1),
        ]),
    Scenario::new("Gideon's Triumph takes a creature that attacked, and none that stayed home")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[WOLF, ELK])
        .hand(P0, &[TRIUMPH])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(WOLF),
            THEM.done_attacking(),
            ME.casts(TRIUMPH),
            THEM.has(Zone::Graveyard, WOLF, 1),
            THEM.controls(ELK, 1),
        ]),
    Scenario::new("With a Gideon the player sacrifices two of the three that attacked")
        .interaction(&[GIDEON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GIDEON, PLAINS, PLAINS])
        .battlefield(P1, &[WOLF, BEARS, names::HILL_GIANT, ELK])
        .hand(P0, &[TRIUMPH])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(WOLF),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.attacks_with(names::HILL_GIANT),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.done_attacking(),
            ME.casts(TRIUMPH),
            THEM.picks(WOLF),
            THEM.picks(names::HILL_GIANT),
            THEM.has(Zone::Graveyard, WOLF, 1),
            THEM.has(Zone::Graveyard, names::HILL_GIANT, 1),
            THEM.controls(BEARS, 1),
            THEM.controls(ELK, 1),
        ]),
    Scenario::new("A creature that blocked on an earlier turn is not sacrificed")
        .battlefield(P0, &[BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[TRIUMPH])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(TRIUMPH),
            ME.has(Zone::Graveyard, TRIUMPH, 1),
            THEM.controls(WOLF, 1),
        ]),
];

/// "Return to your hand target creature or planeswalker card in your graveyard that wasn't put
/// there this combat."
pub const NOT_THIS_COMBAT: &[Scenario] = &[
    Scenario::new("Storrev returns no creature that died in the same combat")
        .battlefield(P0, &[STORREV, BEARS])
        .battlefield(P1, &[WOLF])
        .graveyard(P0, &[ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STORREV),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            THEM.chooses(DecisionKind::BlockTarget, BEARS),
            advance_to(1, TurnStep::CombatDamage),
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ELK, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(15),
        ]),
    Scenario::new("A creature that died before combat this turn returns")
        .interaction(&[BOLT])
        .battlefield(P0, &[STORREV, BEARS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STORREV),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("A creature that died in the beginning of combat step has no trigger return it")
        .interaction(&[BOLT])
        .battlefield(P0, &[STORREV, BEARS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.passes(),
            ME.attacks_with(STORREV),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("A creature that died in the first combat returns in the second")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[STORREV, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[WOLF])
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STORREV),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            THEM.chooses(DecisionKind::BlockTarget, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STORREV),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]),
];

/// "Whenever one or more loyalty counters are removed from Chandra, she deals that much damage to
/// target opponent or planeswalker."
///
/// That the combat damage of several attackers triggers her once is a rules test
/// (`combat/loyalty_removed.rs`), because `XMage` and Forge both trigger her for each attacker.
pub const LOYALTY_REMOVED: &[Scenario] = &[
    Scenario::new("Damage to Chandra, Fire Artisan is dealt on to an opponent")
        .interaction(&[BOLT])
        .battlefield(P0, &[CHANDRA])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANDRA),
            Resolve,
            ME.has_loyalty(CHANDRA, 1),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Chandra deals only as much damage as she had counters, though she has left")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 2)],
        )
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANDRA),
            Resolve,
            ME.has(Zone::Graveyard, CHANDRA, 1),
            THEM.life(18),
        ]),
    Scenario::new("Paying Chandra's loyalty cost deals seven damage before the cards are exiled")
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 7)],
        )
        .library(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(CHANDRA, 2),
            stack(2),
            Resolve,
            THEM.life(13),
            ME.has_cards(Zone::Exile, 0),
            Resolve,
            ME.has_cards(Zone::Exile, 7),
            ME.plays(MOUNTAIN),
            ME.controls(MOUNTAIN, 1),
        ]),
    Scenario::new("An effect that removes every counter from Chandra triggers her once")
        .interaction(&[HEXMAGE])
        .battlefield(P0, &[CHANDRA])
        .battlefield(P1, &[HEXMAGE])
        .actions(&[
            ME.passes(),
            THEM.activates(HEXMAGE, 0),
            THEM.targets(CHANDRA),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("No counters are removed from Chandra as she is destroyed or gains loyalty")
        .interaction(&[VINDICATE])
        .battlefield(P0, &[CHANDRA, PLAINS, SWAMP, SWAMP])
        .hand(P0, &[VINDICATE])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.activates(CHANDRA, 1),
            stack(1),
            Resolve,
            ME.has_loyalty(CHANDRA, 5),
            ME.casts(VINDICATE),
            ME.targets(CHANDRA),
            Resolve,
            ME.has(Zone::Graveyard, CHANDRA, 1),
            stack(0),
            THEM.life(20),
        ]),
];

/// The scenarios by the card that has the effect, for [`super::MODULES`].
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TRIUMPH, ATTACKED_OR_BLOCKED),
    (STORREV, NOT_THIS_COMBAT),
    (CHANDRA, LOYALTY_REMOVED),
    (last_combats::HELLKITE, last_combats::EVERY_OTHER_COMBAT),
    (last_combats::CURSE, last_combats::ENCHANTED_PLAYER_ATTACKED),
    (last_combats::RANGE, last_combats::EACH_FOR_THEIR_ATTACKERS),
    (last_combats::SCOURGE, last_combats::MOST_LIFE_ATTACKED),
    (last_combats::LEADER, last_combats::WITH_A_COMMANDER),
    (last_combats::GORNOG, last_combats::A_COWARD_FOR_EACH),
];
