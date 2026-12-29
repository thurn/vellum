//! Scenarios for resolved graveyard jump-start grants ([CR 702.133a], [CR 603.12]),
//! cast-time ability grants ([CR 702.144a]), granted encore for mana value ([CR 702.141a]),
//! and odd/even blocking restrictions alongside static bloodthirst for other creatures
//! ([CR 702.54a]).
//!
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//! [CR 702.54a]: https://yawgatog.com/resources/magic-rules/#R70254a
//! [CR 702.133a]: https://yawgatog.com/resources/magic-rules/#R702133a
//! [CR 702.141a]: https://yawgatog.com/resources/magic-rules/#R702141a
//! [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Counters, ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props};

const RACER: &str = names::FILIGREE_RACER;
const LECTURER: &str = names::SILVERQUILL_LECTURER;
const FIXER: &str = names::GRAYWATERS_FIXER;
const TWINS: &str = names::TWINS_OF_DISCORD;
const BOLT: &str = names::LIGHTNING_BOLT;
const OUTLAW: &str = names::OONAS_BLACKGUARD;
const LIONS: &str = names::SAVANNAH_LIONS;

/// A resolved effect grants jump-start to a graveyard card for the turn after a reflexive trigger.
const JUMP_START_GRANT: &[Scenario] = &[Scenario::new(
    "resolved jump-start grant lets a graveyard instant be cast by discarding a card, then exiles it",
)
.interaction(&[BOLT])
.hand(P0, &[names::FOREST])
.battlefield(P0, &[RACER, props::VANILLA.card, names::MOUNTAIN])
.player_counters(P0, &[Counters { kind: CounterKind::Energy, count: 2 }])
.graveyard(P0, &[BOLT])
.actions(&[
    ME.activates(RACER, 3),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(RACER),
    Resolve,
    ME.yes(),
    ME.player_counters(CounterKind::Energy, 0),
    Resolve,
    Action::Cast {
        player: P0,
        card: BOLT,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(0),
    },
    ME.targets_player(THEM),
    Resolve,
    THEM.life(17),
    ME.has(Zone::Exile, BOLT, 1),
])];

/// `Governed::GrantCastAbility` grants demonstrate to matching creature spells as they are cast.
const CAST_ABILITY_GRANT: &[Scenario] =
    &[
        Scenario::new("granted demonstrate copies a creature spell for its caster and an opponent")
            .battlefield(P0, &[LECTURER, names::FOREST, names::FOREST])
            .hand(P0, &[names::GRIZZLY_BEARS])
            .actions(&[
                ME.casts(names::GRIZZLY_BEARS),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                Resolve,
                THEM.controls(names::GRIZZLY_BEARS, 1),
                ME.controls(names::GRIZZLY_BEARS, 2),
            ]),
    ];

/// `Modification::GrantEncoreForManaValue` grants encore for generic mana equal to mana value.
const ENCORE_FOR_MANA_VALUE: &[Scenario] = &[Scenario::new(
    "granted encore exiles an outlaw creature card for its mana value, attacks, and sacrifices at end step",
)
.interaction(&[OUTLAW])
.battlefield(P0, &[FIXER, names::SWAMP, names::SWAMP])
.graveyard(P0, &[OUTLAW])
.actions(&[
    ME.activates_given(OUTLAW, 0),
    ME.has(Zone::Exile, OUTLAW, 1),
    Resolve,
    ME.controls(OUTLAW, 1),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(OUTLAW),
    ME.answers(DecisionKind::Attacker, Pick::Done),
    advance_to(1, TurnStep::End),
    Resolve,
    ME.controls(OUTLAW, 0),
])];

/// Odd/even blocking restriction (zero is even) and static bloodthirst for other colorless creatures.
const PARITY_BLOCK_AND_BLOODTHIRST: &[Scenario] = &[Scenario::new(
    "choosing even stops zero and even mana value creatures from blocking while odd can block",
)
.interaction(&[LIONS])
.battlefield(P0, &[TWINS])
.battlefield(P1, &[names::ORNITHOPTER, LIONS, names::GRIZZLY_BEARS])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(TWINS),
    Resolve,
    ME.chooses_named("Even"),
    THEM.deciding(DecisionKind::Blocker, 2),
    THEM.chooses(DecisionKind::Blocker, LIONS),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.life(20),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RACER, JUMP_START_GRANT),
    (LECTURER, CAST_ABILITY_GRANT),
    (FIXER, ENCORE_FOR_MANA_VALUE),
    (TWINS, PARITY_BLOCK_AND_BLOODTHIRST),
];
