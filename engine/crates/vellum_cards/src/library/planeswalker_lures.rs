//! Attacks counted as they were declared ([CR 508.1k]), and creatures that must attack one
//! planeswalker during their controller's next turn ([CR 508.1d]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const KYTHEON: &str = names::KYTHEON_HERO_OF_AKROS;
/// Its back face, a planeswalker with loyalty 3.
const GIDEON: &str = names::GIDEON_BATTLE_FORGED;
/// "Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are
/// tapped and attacking."
const WARLEADER: &str = names::LEONIN_WARLEADER;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Destroy target creature or planeswalker."
const DOWNFALL: &str = names::HEROS_DOWNFALL;
/// A 2/2, a 3/3 and a 2/1.
const BEARS: &str = props::GREEN_CREATURE.card;
const COURSER: &str = names::CENTAUR_COURSER;
const ELK: &str = props::VANILLA.card;
const WALKER: &str = props::PLANESWALKER.card;

const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// "At end of combat, if [this creature] and at least two other creatures attacked this combat"
const ALONGSIDE: &[Scenario] = &[
    Scenario::new("with two other attackers it is exiled and returns transformed")
        .battlefield(P0, &[KYTHEON, BEARS, ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KYTHEON),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            advance_to(1, TurnStep::EndOfCombat),
            stack(1),
            Resolve,
            ME.controls(GIDEON, 1),
            ME.creature(GIDEON, false),
            ME.has_loyalty(GIDEON, 3),
        ]),
    Scenario::new("an attacker that died in combat still attacked")
        .battlefield(P0, &[KYTHEON, BEARS, ELK])
        .battlefield(P1, &[COURSER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KYTHEON),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            THEM.chooses(DecisionKind::Blocker, COURSER),
            THEM.chooses(DecisionKind::BlockTarget, ELK),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, ELK, 1),
            stack(1),
            Resolve,
            ME.controls(GIDEON, 1),
        ]),
    Scenario::new("creatures put onto the battlefield attacking never attacked")
        .interaction(&[WARLEADER])
        .battlefield(P0, &[KYTHEON, WARLEADER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KYTHEON),
            ME.attacks_with(WARLEADER),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(KYTHEON, 1),
        ]),
    Scenario::new("the attackers of an earlier combat are not counted in the next")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[KYTHEON, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KYTHEON),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KYTHEON),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(KYTHEON, 1),
        ]),
    Scenario::new("destroyed before the ability resolves, it stays in the graveyard")
        .interaction(&[BOLT])
        .battlefield(P0, &[KYTHEON, BEARS, ELK])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(KYTHEON),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            advance_to(1, TurnStep::EndOfCombat),
            stack(1),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(KYTHEON),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, KYTHEON, 1),
            ME.controls(GIDEON, 0),
        ]),
];

const LURE: Scenario = Scenario::setup()
    .permanents(
        P0,
        &[
            Permanent::new(KYTHEON)
                .transformed()
                .counters(vellum_card::CounterKind::Loyalty, 3),
            Permanent::new(WALKER).counters(vellum_card::CounterKind::Loyalty, 3),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
        ],
    )
    .battlefield(P1, &[ELK, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .library(P0, &[ISLAND, ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND, ISLAND]);

/// "Up to one target creature an opponent controls attacks [this planeswalker] during its
/// controller's next turn if able."
const MUST_ATTACK_THIS: &[Scenario] = &[
    LURE.titled("the creature must attack that planeswalker in its controller's next turn alone")
        .actions(&[
            ME.activates(GIDEON, 0),
            ME.target_count(1),
            Resolve,
            ME.has_loyalty(GIDEON, 5),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Attacking with it, and attacking Gideon, are the one choice each: nothing is asked.
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(ELK, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(GIDEON, 3),
            ME.has_loyalty(WALKER, 3),
            ME.life(20),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Attacking with it, or not attacking.
            THEM.deciding(DecisionKind::Attacker, 2),
        ]),
    LURE.titled("an additional combat of that turn has the requirement too")
        .interaction(&[ASSAULT])
        .hand(P1, &[ASSAULT])
        .actions(&[
            ME.activates(GIDEON, 0),
            ME.target_count(1),
            Resolve,
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(GIDEON, 3),
            THEM.casts(ASSAULT),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(GIDEON, 1),
            ME.life(20),
        ]),
    LURE.titled("once the planeswalker has left, the creature may attack or not")
        .interaction(&[DOWNFALL])
        .hand(P0, &[DOWNFALL])
        .actions(&[
            ME.activates(GIDEON, 0),
            ME.target_count(1),
            Resolve,
            ME.casts(DOWNFALL),
            ME.targets(GIDEON),
            Resolve,
            ME.controls(GIDEON, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
        ]),
    LURE.titled("with no target nothing is required").actions(&[
        ME.activates(GIDEON, 0),
        ME.target_count(0),
        Resolve,
        ME.has_loyalty(GIDEON, 5),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.deciding(DecisionKind::Attacker, 2),
    ]),
];

/// "Until end of turn, [this] becomes a 4/4 Human Soldier creature with indestructible that's still
/// a planeswalker. Prevent all damage that would be dealt to him this turn."
const BECOMES_A_CREATURE: &[Scenario] = &[LURE
    .titled("as a creature he keeps his loyalty, and damage from two sources is prevented")
    .interaction(&[BOLT])
    .hand(P0, &[BOLT, BOLT])
    .replace_permanents(
        P0,
        &[
            Permanent::new(KYTHEON)
                .transformed()
                .counters(vellum_card::CounterKind::Loyalty, 3),
            Permanent::new(MOUNTAIN),
            Permanent::new(MOUNTAIN),
        ],
    )
    .actions(&[
        ME.activates(GIDEON, 2),
        Resolve,
        ME.pt(GIDEON, 4, 4),
        ME.has_subtype(GIDEON, vellum_card::Subtype::Human, true),
        ME.has_subtype(GIDEON, vellum_card::Subtype::Soldier, true),
        ME.has_subtype(GIDEON, vellum_card::Subtype::Gideon, true),
        ME.casts(BOLT),
        ME.targets(GIDEON),
        Resolve,
        ME.casts(BOLT),
        ME.targets(GIDEON),
        Resolve,
        ME.has_loyalty(GIDEON, 3),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        ME.creature(GIDEON, false),
        ME.has_loyalty(GIDEON, 3),
    ])];

/// Both faces' clauses, under the card.
const FACES: &[Scenario] = &[
    ALONGSIDE[0],
    ALONGSIDE[1],
    ALONGSIDE[2],
    ALONGSIDE[3],
    ALONGSIDE[4],
    MUST_ATTACK_THIS[0],
    MUST_ATTACK_THIS[1],
    MUST_ATTACK_THIS[2],
    MUST_ATTACK_THIS[3],
    BECOMES_A_CREATURE[0],
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(KYTHEON, FACES)];
