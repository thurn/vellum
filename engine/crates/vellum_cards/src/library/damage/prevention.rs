//! Damage prevention can depend on the source. Its additional effect still happens for
//! unpreventable damage (see CR 615.12).

use vellum_engine::{DecisionKind, TurnStep, Zone, card::FaceIx, state::CounterKind};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BEAST: &str = names::QUESTING_BEAST;
const KNIGHT: &str = names::OATHSWORN_KNIGHT;
const CAT: &str = names::SACRED_CAT;
const CADET: &str = names::EAGER_CADET;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = names::GRIZZLY_BEARS;
const SAMBAR: &str = props::VANILLA.card;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const BOLT: &str = names::LIGHTNING_BOLT;
const FOUR: Permanent = Permanent::new(KNIGHT).counters(CounterKind::PlusOne, 4);
const CAPRIDOR: &str = names::STORMWILD_CAPRIDOR;
const STOMP: &str = names::BONECRUSHER_GIANT;

pub const NONCOMBAT: &[Scenario] = &[
    // Three damage would kill the 1/3, which instead gets three counters.
    Scenario::new("Stormwild Capridor prevents noncombat damage and gets that many counters")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[CAPRIDOR])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(CAPRIDOR),
            Resolve,
            THEM.counters(CAPRIDOR, CounterKind::PlusOne, 3),
            THEM.pt(CAPRIDOR, 4, 6),
        ]),
    Scenario::new("Stormwild Capridor is dealt combat damage as usual")
        .interaction(&[GIANT])
        .battlefield(P0, &[GIANT])
        .battlefield(P1, &[CAPRIDOR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            THEM.chooses(DecisionKind::Blocker, CAPRIDOR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, CAPRIDOR, 1),
        ]),
    // Stomp's two damage can't be prevented, so none is prevented and no counter is put.
    Scenario::new("Stormwild Capridor gets no counters for damage that can't be prevented")
        .interaction(&[STOMP])
        .hand(P0, &[STOMP])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[CAPRIDOR])
        .actions(&[
            ME.casts_face(STOMP, FaceIx::BACK),
            ME.targets(CAPRIDOR),
            Resolve,
            THEM.counters(CAPRIDOR, CounterKind::PlusOne, 0),
            THEM.controls(CAPRIDOR, 1),
        ]),
];

pub const COMBAT_SOURCES: &[Scenario] = &[
    // The three damage is lethal only if it is dealt and the Knight loses one counter.
    Scenario::new("Questing Beast lets another attacker deal lethal damage through prevention")
        .interaction(&[KNIGHT, GIANT])
        .battlefield(P0, &[BEAST, GIANT])
        .permanents(P1, &[FOUR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, KNIGHT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, KNIGHT, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
        ]),
    // Lifelink shows that damage was dealt on the opponent's turn. A counter lost for each
    // source would leave the Knight with lethal damage.
    Scenario::new("Two blockers deal unpreventable damage and remove one counter together")
        .interaction(&[KNIGHT, CAT, CADET])
        .permanents(P0, &[FOUR])
        .battlefield(P0, &[BEARS])
        .permanents(P1, &[Permanent::new(BEAST).tapped()])
        .battlefield(P1, &[CAT, CADET])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KNIGHT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, CAT),
            THEM.chooses(DecisionKind::Blocker, CADET),
            ME.chooses(DecisionKind::DamageDivision, CAT),
            ME.chooses(DecisionKind::DamageDivision, CADET),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(21),
            ME.counters(KNIGHT, CounterKind::PlusOne, 3),
        ]),
];

pub const ONE_COUNTER: &[Scenario] = &[
    // Both blockers deal damage at the same time (see CR 510.2). The attacker's controller
    // has Questing Beast, so neither blocker's damage bypasses prevention.
    Scenario::new("Oathsworn Knight loses just one counter to two blockers")
        .interaction(&[BEAST])
        .permanents(P0, &[FOUR])
        .battlefield(P0, &[BEAST])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KNIGHT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, SAMBAR),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            ME.chooses(DecisionKind::DamageDivision, SAMBAR),
            advance_to(1, TurnStep::PostcombatMain),
            ME.counters(KNIGHT, CounterKind::PlusOne, 3),
        ]),
    // A point of noncombat damage left marked would kill the Knight as it becomes 1/1.
    Scenario::new("Oathsworn Knight prevents each separate instance of noncombat damage")
        .interaction(&[BEAST, SORCERER, BOLT])
        .battlefield(P0, &[BEAST, SORCERER, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .permanents(P1, &[FOUR])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets(KNIGHT),
            Resolve,
            THEM.counters(KNIGHT, CounterKind::PlusOne, 3),
            ME.casts(BOLT),
            ME.targets(KNIGHT),
            Resolve,
            THEM.counters(KNIGHT, CounterKind::PlusOne, 2),
            ME.casts(BOLT),
            ME.targets(KNIGHT),
            Resolve,
            THEM.pt(KNIGHT, 1, 1),
        ]),
];

const SHIELD_SPELL: &str = names::CHANNEL_HARM;
const WATCH_SPELL: &str = names::ARCBOND;
const WHITE: &str = names::PLAINS;
const RED: &str = names::MOUNTAIN;
const SHOCK: &str = names::SHOCK;

pub const SHIELD: &[Scenario] = &[
    Scenario::new("Channel Harm prevents damage to you and may deal it to the original target")
        .interaction(&[BOLT])
        .battlefield(P0, &[WHITE; 6])
        .hand(P0, &[SHIELD_SPELL])
        .battlefield(P1, &[RED, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(SHIELD_SPELL),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Channel Harm can prevent damage to your creature without dealing it")
        .interaction(&[SHOCK, CADET])
        .battlefield(P0, &[WHITE, WHITE, WHITE, WHITE, WHITE, WHITE, CADET])
        .hand(P0, &[SHIELD_SPELL])
        .battlefield(P1, &[RED, BEARS])
        .hand(P1, &[SHOCK])
        .actions(&[
            ME.casts(SHIELD_SPELL),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(CADET),
            Resolve,
            ME.no(),
            ME.controls(CADET, 1),
            THEM.controls(BEARS, 1),
        ]),
];

pub const WATCH: &[Scenario] = &[Scenario::new(
    "Arcbond repeats for each hit and the lethal hit uses the last known creature",
)
.interaction(&[SORCERER, SHOCK, GIANT])
.battlefield(P0, &[RED, RED, RED, RED, SORCERER])
.hand(P0, &[WATCH_SPELL, SHOCK])
.battlefield(P1, &[GIANT, BEARS])
.actions(&[
    ME.casts(WATCH_SPELL),
    ME.targets(GIANT),
    Resolve,
    ME.activates(SORCERER, 0),
    ME.targets(GIANT),
    Resolve,
    stack(1),
    Resolve,
    ME.life(19),
    THEM.life(19),
    THEM.controls(GIANT, 1),
    THEM.controls(BEARS, 1),
    ME.casts(SHOCK),
    ME.targets(GIANT),
    Resolve,
    THEM.has(Zone::Graveyard, GIANT, 1),
    stack(1),
    Resolve,
    ME.life(17),
    THEM.life(17),
    THEM.has(Zone::Graveyard, BEARS, 1),
    stack(0),
])];
