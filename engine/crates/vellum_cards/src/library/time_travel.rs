//! Time travel ([`vellum_card::CounterChoice::TimeTravel`]), on Wibbly-wobbly, Timey-wimey, which
//! then has its controller draw a card.

use vellum_card_shared::props::Prop;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, stack};

use crate::names;

const TRAVEL: &str = names::WIBBLY_WOBBLY_TIMEY_WIMEY;
/// A creature whose time counters do nothing by themselves.
const BEARER: &str = Prop::Vanilla;
/// The card drawn.
const DRAWN: &str = Prop::Sorcery;
/// A 3/3 with vanishing that deals 1 damage as it enters and as it leaves.
const MARAUDERS: &str = names::KELDON_MARAUDERS;
/// A sorcery with "Suspend 1—{R}" that deals 3 damage.
const RIFT_BOLT: &str = names::RIFT_BOLT;
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const TIME: CounterKind = CounterKind::Time;

const LANDS: [Permanent; 3] = [
    Permanent::new(ISLAND),
    Permanent::new(ISLAND),
    Permanent::new(MOUNTAIN),
];

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Time travel adds to a permanent and takes a suspended card's last counter")
        .interaction(&[RIFT_BOLT])
        .permanents(
            P0,
            &[
                LANDS[0],
                LANDS[1],
                LANDS[2],
                Permanent::new(BEARER).counters(TIME, 2),
            ],
        )
        .hand(P0, &[RIFT_BOLT, TRAVEL])
        .library(P0, &[DRAWN])
        .actions(&[
            ME.activates(RIFT_BOLT, 1),
            ME.casts(TRAVEL),
            Resolve,
            // Both of the candidates are picked, so nothing asks for an end.
            ME.picks_up_to(BEARER),
            ME.picks_up_to(RIFT_BOLT),
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.answers(DecisionKind::YesNo, Pick::No),
            ME.counters(BEARER, TIME, 3),
            ME.has(Zone::Hand, DRAWN, 1),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RIFT_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Time travel changes two permanents in opposite directions and skips a third")
        .interaction(&[MARAUDERS])
        .permanents(
            P0,
            &[
                LANDS[0],
                LANDS[1],
                Permanent::new(BEARER).counters(TIME, 2),
                Permanent::new(MARAUDERS).counters(TIME, 1),
                Permanent::new(Prop::Artifact).counters(TIME, 1),
            ],
        )
        .permanents(P1, &[Permanent::new(BEARER).counters(TIME, 2)])
        .hand(P0, &[TRAVEL])
        .library(P0, &[DRAWN])
        .actions(&[
            ME.casts(TRAVEL),
            Resolve,
            ME.picks_up_to(MARAUDERS),
            ME.picks_up_to(BEARER),
            ME.done_picking(),
            ME.answers(DecisionKind::YesNo, Pick::No),
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.counters(BEARER, TIME, 3),
            ME.counters(Prop::Artifact, TIME, 1),
            THEM.counters(BEARER, TIME, 2),
            ME.has(Zone::Hand, DRAWN, 1),
            // The last counter is gone, so vanishing sacrifices it.
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, MARAUDERS, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Time travel takes the last counter from a stolen permanent")
        .interaction(&[ACT_OF_TREASON, MARAUDERS])
        .permanents(
            P0,
            &[
                LANDS[0],
                LANDS[1],
                LANDS[2],
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .permanents(P1, &[Permanent::new(MARAUDERS).counters(TIME, 1)])
        .hand(P0, &[ACT_OF_TREASON, TRAVEL])
        .library(P0, &[DRAWN])
        .actions(&[
            ME.casts(ACT_OF_TREASON),
            Resolve,
            ME.casts(TRAVEL),
            Resolve,
            ME.picks_up_to(MARAUDERS),
            ME.answers(DecisionKind::YesNo, Pick::No),
            Resolve,
            THEM.has(Zone::Graveyard, MARAUDERS, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Time travel may choose nothing, and the card is still drawn")
        .permanents(
            P0,
            &[LANDS[0], LANDS[1], Permanent::new(BEARER).counters(TIME, 2)],
        )
        .hand(P0, &[TRAVEL])
        .library(P0, &[DRAWN])
        .actions(&[
            ME.casts(TRAVEL),
            Resolve,
            ME.done_picking(),
            ME.counters(BEARER, TIME, 2),
            ME.has(Zone::Hand, DRAWN, 1),
        ]),
    Scenario::new("Time travel with no time counter asks nothing, and the card is drawn")
        .permanents(P0, &[LANDS[0], LANDS[1], Permanent::new(BEARER)])
        .hand(P0, &[TRAVEL])
        .library(P0, &[DRAWN])
        .actions(&[
            ME.casts(TRAVEL),
            Resolve,
            ME.controls(BEARER, 1),
            ME.has(Zone::Hand, DRAWN, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(TRAVEL, SCENARIOS)];
