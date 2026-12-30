//! One more copy of a spell than an effect makes ([CR 614.5]), with a target of its own, and what
//! happens "whenever you copy a spell", which each of the copies sets off ([CR 707.10]).
//!
//! [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_card::CounterKind;
use vellum_engine::{Seat, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const STAFF: &str = names::TWINNING_STAFF;
const PARNESSE: &str = names::PARNESSE_THE_SUBTLE_BRUSH;
const STORM: &str = names::STORM_OF_FORMS;
const REVERBERATE: &str = names::REVERBERATE;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const THIRD: Player = Player(Seat::P2);
const PLUS: CounterKind = CounterKind::PlusOne;

const EXTRA: &[Scenario] = &[
    Scenario::new("two Twinning Staffs add two copies, each with a target of its own")
        .interaction(&[BOLT, REVERBERATE])
        .battlefield(P0, &[STAFF, STAFF, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, REVERBERATE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(REVERBERATE),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            ME.targets_player(ME),
            stack(4),
            // The copies may resolve in any order, before the first Bolt.
            Resolve,
            Resolve,
            Resolve,
            ME.life(17),
            THEM.life(14),
            Resolve,
            THEM.life(11),
        ]),
    Scenario::new("a Twinning Staff the opponent controls adds nothing")
        .interaction(&[BOLT, REVERBERATE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[STAFF])
        .hand(P0, &[BOLT, REVERBERATE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(REVERBERATE),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
];

/// Parnesse with a Lightning Bolt to copy, among three players.
const COPIED: Scenario = Scenario::setup()
    .seats(3)
    .battlefield(P0, &[PARNESSE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[BOLT, REVERBERATE]);

/// The opponent's Bolt at Parnesse or its controller.
const AIMED: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[PARNESSE])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT]);

const SHARED: &[Scenario] = &[
    COPIED
        .titled("the opponent Parnesse targets copies the spell and aims their copy")
        .interaction(&[BOLT, REVERBERATE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(REVERBERATE),
            Resolve,
            ME.targets_player(THEM),
            ME.target_count(1),
            ME.targets_player(THIRD),
            // The Bolt, its copy and the trigger.
            stack(3),
            Resolve,
            THIRD.yes(),
            THIRD.targets_player(THIRD),
            stack(3),
            Resolve,
            THIRD.life(17),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.life(20),
        ]),
    COPIED
        .titled("the opponent Parnesse targets may leave the spell alone")
        .interaction(&[BOLT, REVERBERATE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(REVERBERATE),
            Resolve,
            ME.targets_player(THEM),
            ME.target_count(1),
            ME.targets_player(THIRD),
            Resolve,
            THIRD.no(),
            Resolve,
            Resolve,
            THEM.life(14),
            THIRD.life(20),
        ]),
    AIMED
        .titled("a spell aimed at Parnesse's controller is countered unless its caster pays 4 life")
        .interaction(&[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            stack(2),
            Resolve,
            THEM.no(),
            stack(0),
            THEM.life(20),
            ME.life(20),
        ]),
    AIMED
        .titled("a caster who pays 4 life for Parnesse keeps the spell")
        .interaction(&[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.yes(),
            THEM.life(16),
            Resolve,
            ME.life(17),
        ]),
    AIMED
        .titled("a caster with 3 life can't pay for Parnesse")
        .interaction(&[BOLT])
        .life(P1, 3)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(PARNESSE),
            Resolve,
            stack(0),
            THEM.life(3),
        ]),
];

const KINDS: &[Scenario] = &[
    // +1/+1 counters are one kind however many permanents have them.
    Scenario::new("Storm of Forms is copied once for each kind of counter")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .permanents(
            P0,
            &[
                Permanent::new(BEARS).counters(PLUS, 2),
                Permanent::new(BEARS).counters(PLUS, 1),
                Permanent::new(props::ARTIFACT.card).counters(CounterKind::Charge, 1),
            ],
        )
        .battlefield(
            P1,
            &[WOLF, props::FLIER.card, props::COLORLESS_CREATURE.card],
        )
        .hand(P0, &[STORM])
        .actions(&[
            ME.casts(STORM),
            ME.targets(WOLF),
            stack(2),
            Resolve,
            ME.targets(props::FLIER.card),
            ME.targets(props::COLORLESS_CREATURE.card),
            stack(3),
            Resolve,
            Resolve,
            THEM.controls(props::COLORLESS_CREATURE.card, 0),
            THEM.controls(props::FLIER.card, 0),
            THEM.controls(WOLF, 1),
            Resolve,
            THEM.controls(WOLF, 0),
        ]),
    Scenario::new("Storm of Forms is not copied without counters of its caster's")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .permanents(P1, &[Permanent::new(BEARS).counters(PLUS, 1)])
        .hand(P0, &[STORM])
        .actions(&[
            ME.casts(STORM),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(STAFF, EXTRA), (PARNESSE, SHARED), (STORM, KINDS)];
