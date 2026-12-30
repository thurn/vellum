//! Applying reductions, life-for-mana-value alternative costs, and cascade to the next matching
//! spell this turn ([`vellum_card::NextSpellEffect::NextSpellReduction`],
//! [`vellum_card::NextSpellEffect::NextSpellLifeCost`],
//! [`vellum_card::NextSpellEffect::NextSpellCascade`]), plus immediate life-for-mana-value cast
//! offers ([`vellum_card::CastTerms::pay_life_mana_value`]).
//!
//! [CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189): "An alternative cost is a cost
//! listed in a spell's text, or applied to it from another effect, that its controller may pay
//! rather than paying the spell's mana cost."
//! [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the mana
//! cost or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
//! increases, and minus all cost reductions."
//! [CR 702.85a](https://yawgatog.com/resources/magic-rules/#R70285a): "Cascade is a triggered
//! ability that functions only while the spell with cascade is on the stack."

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const CULTIST: &str = names::MUTATED_CULTIST;
const BLOODCASTER: &str = names::MARSHLAND_BLOODCASTER;
const STAGECOACH: &str = names::SMOLDERING_STAGECOACH;
const MINDRENDER: &str = names::BISMUTH_MINDRENDER;

const BEARS: &str = names::GRIZZLY_BEARS;
const DRAGON: &str = names::SHIVAN_DRAGON;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const SHOCK: &str = names::SHOCK;
const BLAZE: &str = names::BLAZE;
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const TITAN: &str = names::KOZILEK_THE_GREAT_DISTORTION;
const FULL_THROTTLE: &str = names::FULL_THROTTLE;

/// Paying life equal to mana value instead of mana cost (granted slot 3, `COST_FROM`).
const FOR_LIFE: Castings = Castings::NONE.with_keyed(3);

const fn casts(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Mutated Cultist: removes all counters (> 5, across kinds) and reduces the next spell's generic
/// cost by the exact removed count, consumed on the next spell or at end of turn.
pub const CULTIST_SCENARIOS: &[Scenario] = &[
    // Removing 6 +1/+1 counters reduces Shivan Dragon ({4}{R}{R}) by {6} generic to {R}{R}
    // (no truncation at 5).
    Scenario::new("removing six counters reduces the next spell by six generic mana")
        .interaction(&[DRAGON])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 6)],
        )
        .hand(P0, &[CULTIST, DRAGON])
        .actions(&[
            ME.casts(CULTIST),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.controls(CULTIST, 1),
            ME.casts(DRAGON),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    // Removing 0 counters (target with no counters) leaves the next spell at full cost.
    Scenario::new("removing zero counters gives no cost reduction")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[CULTIST, BEARS])
        .actions(&[
            ME.casts(CULTIST),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.controls(CULTIST, 1),
            // Only one Forest untapped: cannot cast Grizzly Bears ({1}{G}).
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    // An intervening spell consumes the reduction, so a second spell pays full cost.
    Scenario::new("casting an intervening spell consumes the cost reduction")
        .interaction(&[BOLT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, FOREST])
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 3)],
        )
        .hand(P0, &[CULTIST, BOLT, BEARS])
        .actions(&[
            ME.casts(CULTIST),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            // Lightning Bolt consumed the {3} reduction; Grizzly Bears ({1}{G}) is uncastable
            // with only one Forest left.
            ME.deciding(DecisionKind::Priority, 1),
        ]),
];

/// Marshland Bloodcaster: next spell this turn may be cast by paying life equal to its mana value,
/// consumed even if declined, and expires at end of turn.
pub const BLOODCASTER_SCENARIOS: &[Scenario] = &[
    // Pay 6 life instead of {4}{R}{R} for Shivan Dragon.
    Scenario::new("next spell can be cast by paying life equal to its mana value")
        .interaction(&[DRAGON])
        .battlefield(P0, &[BLOODCASTER, SWAMP, SWAMP])
        .hand(P0, &[DRAGON])
        .actions(&[
            ME.activates(BLOODCASTER, 0),
            Resolve,
            casts(DRAGON, FOR_LIFE),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.life(14),
        ]),
    // Casting the next spell for mana consumes the life-cost offer so a second spell cannot use it.
    Scenario::new("declining life payment on the next spell consumes the offer")
        .interaction(&[DRAGON])
        .battlefield(P0, &[BLOODCASTER, SWAMP, SWAMP, FOREST, FOREST])
        .hand(P0, &[BEARS, DRAGON])
        .actions(&[
            ME.activates(BLOODCASTER, 0),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.life(20),
            // Shivan Dragon cannot be cast for life now that Grizzly Bears consumed the mark.
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    // Cost increases still apply alongside paying life for mana value (CR 601.2f).
    Scenario::new("tax is paid alongside next-spell life cost")
        .interaction(&[DIVINATION, THALIA])
        .battlefield(P0, &[BLOODCASTER, SWAMP, SWAMP, ISLAND])
        .battlefield(P1, &[THALIA])
        .hand(P0, &[DIVINATION])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(BLOODCASTER, 0),
            Resolve,
            casts(DIVINATION, FOR_LIFE),
            Resolve,
            ME.life(17),
            ME.tapped(ISLAND, 1),
        ]),
    // X is 0 when paying life instead of mana cost (CR 107.3b).
    Scenario::new("paying life for an X spell forces X to zero")
        .interaction(&[BLAZE])
        .battlefield(P0, &[BLOODCASTER, SWAMP, SWAMP])
        .hand(P0, &[BLAZE])
        .actions(&[
            ME.activates(BLOODCASTER, 0),
            Resolve,
            casts(BLAZE, FOR_LIFE),
            ME.targets_player(THEM),
            Resolve,
            ME.life(19),
            THEM.life(20),
        ]),
    // The offer expires at end of turn.
    Scenario::new("unused next-spell life cost expires at end of turn")
        .interaction(&[DRAGON])
        .battlefield(P0, &[BLOODCASTER, SWAMP, SWAMP])
        .hand(P0, &[DRAGON])
        .library(P0, &[DRAGON, DRAGON])
        .actions(&[
            ME.activates(BLOODCASTER, 0),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            // Next turn: Pass + Activate Bloodcaster only (no mana or life-cost offer for Dragon).
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// Smoldering Stagecoach: separate instant and sorcery cascade grants, intervening spells leave
/// unmatched grants intact, multiple attacks stack cascade triggers, and grants expire at end of turn.
pub const STAGECOACH_SCENARIOS: &[Scenario] = &[
    // Attacking grants separate instant and sorcery cascade; an intervening creature spell
    // consumes neither, and then casting an instant and a sorcery each trigger cascade.
    Scenario::new("instant and sorcery cascade grants expire separately past a creature spell")
        .interaction(&[DIVINATION, BOLT, SHOCK])
        .battlefield(
            P0,
            &[
                STAGECOACH, BEARS, FOREST, FOREST, ISLAND, ISLAND, ISLAND, MOUNTAIN,
            ],
        )
        .hand(P0, &[BEARS, DIVINATION, BOLT])
        .library(P0, &[SHOCK, PLAINS, BEARS, PLAINS, PLAINS])
        .actions(&[
            // Crew 2 with Grizzly Bears (auto-taps sole creature).
            ME.activates(STAGECOACH, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STAGECOACH),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            // Intervening creature spell does not consume either cascade grant.
            ME.casts(BEARS),
            Resolve,
            // Sorcery spell triggers cascade (finds Shock, MV 1 < 3) and leaves instant grant.
            ME.casts(DIVINATION),
            ME.passes(),
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
    // Attacking twice in one turn (via Full Throttle's extra combat phases) grants two separate
    // cascade instances to the next sorcery, each triggering separately (CR 702.85b).
    Scenario::new("two cascade grants on the same spell type trigger separately")
        .interaction(&[DIVINATION, SHOCK, FULL_THROTTLE])
        .battlefield(
            P0,
            &[
                STAGECOACH, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[FULL_THROTTLE, DIVINATION])
        .library(P0, &[SHOCK, SHOCK, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(STAGECOACH, 2),
            Resolve,
            ME.casts(FULL_THROTTLE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STAGECOACH),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STAGECOACH),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            // Third combat phase from Full Throttle: decline attacking.
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(DIVINATION),
            // First cascade trigger resolves and casts first Shock.
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            // Second cascade trigger resolves and casts second Shock.
            ME.passes(),
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
    // Unused cascade grants expire at end of turn.
    Scenario::new("unused cascade grants expire at end of turn")
        .interaction(&[DIVINATION, SHOCK])
        .battlefield(P0, &[STAGECOACH, BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[SHOCK, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(STAGECOACH, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STAGECOACH),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            // On the next turn, Divination has no cascade trigger.
            ME.casts(DIVINATION),
            Resolve,
            ME.has(Zone::Graveyard, SHOCK, 0),
        ]),
];

/// Bismuth Mindrender: combat damage exiles lands until a nonland card, offers immediate cast
/// paying life equal to its mana value, skips lands in exile, leaves no permission on decline,
/// and refuses unpayable life costs.
pub const MINDRENDER_SCENARIOS: &[Scenario] = &[
    // Exiles two lands and then Grizzly Bears (MV 2); cast by paying 2 life while lands stay exiled.
    Scenario::new("exiles until a nonland and casts it by paying life equal to mana value")
        .battlefield(P0, &[MINDRENDER])
        .library(P1, &[PLAINS, ISLAND, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MINDRENDER),
            advance_to(1, TurnStep::CombatDamage),
            ME.passes(),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.life(18),
            THEM.has(Zone::Exile, PLAINS, 1),
            THEM.has(Zone::Exile, ISLAND, 1),
        ]),
    // Declining the offer leaves the nonland card in exile with no lasting permission.
    Scenario::new("declining the cast offer leaves the card exiled with no permission")
        .battlefield(P0, &[MINDRENDER])
        .library(P1, &[PLAINS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MINDRENDER),
            advance_to(1, TurnStep::CombatDamage),
            ME.passes(),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, PLAINS, 1),
            ME.life(20),
            advance_to(1, TurnStep::PostcombatMain),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    // Unpayable life cost (mana value 10 > 5 life) cannot be cast and stays exiled.
    Scenario::new("cannot cast the exiled card when life is less than its mana value")
        .interaction(&[TITAN])
        .life(P0, 5)
        .battlefield(P0, &[MINDRENDER])
        .library(P1, &[TITAN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MINDRENDER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.has(Zone::Exile, TITAN, 1),
            ME.life(5),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (CULTIST, CULTIST_SCENARIOS),
    (BLOODCASTER, BLOODCASTER_SCENARIOS),
    (STAGECOACH, STAGECOACH_SCENARIOS),
    (MINDRENDER, MINDRENDER_SCENARIOS),
];
