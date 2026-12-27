//! Another counter of a kind already on a permanent ([CR 122.1]): "A counter is a marker placed
//! on an object or player". A spell whose X is the mana value of what its cost sacrifices
//! ([CR 107.3a]), a reduction of Equipment abilities that target one creature ([CR 601.2f]), a
//! token whose power alone is the X it was created with ([CR 111.3]), flashback a card has only
//! while a condition holds ([CR 702.34a]), and one choice of the battlefield or the hand for all
//! the cards a look takes ([CR 701.20a]).
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
//! [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
//! [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::names::{
    BALDUVIAN_BEARS as OTHER_BEARS, BATTLEGROWTH, BIRDS_OF_PARADISE as BIRDS,
    BLADEGRAFT_ASPIRANT as ASPIRANT, FOREST, GIANT_GROWTH as GROWTH,
    GREEN_SUNS_TWILIGHT as TWILIGHT, GRIZZLY_BEARS as BEARS, ICHORMOON_GAUNTLET as GAUNTLET,
    ISLAND, LIGHTNING_SPEAR as SPEAR, MOUNTAIN, NAHIRIS_SACRIFICE as SACRIFICE,
    PHYREXIAN_TOWER as TOWER, PLAINS, SAVANNAH_LIONS as LIONS, UNDERWORLD_BREACH as BREACH,
    URABRASKS_FORGE as FORGE, VIRAL_SPAWNING as SPAWNING,
};

const HORROR: &str = "Phyrexian Horror Token";

/// Battlegrowth's trigger finds one kind on the creature, so nothing is asked; once it has
/// two, Giant Growth's trigger asks which kind gets another.
const COUNTERS: &[Scenario] =
    &[
        Scenario::new("Ichormoon Gauntlet puts another counter of the kind chosen")
            .interaction(&[BATTLEGROWTH, GROWTH])
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new(GAUNTLET),
                    Permanent::new(BEARS).counters(CounterKind::Charge, 1),
                    Permanent::new(FOREST),
                    Permanent::new(FOREST),
                ],
            )
            .hand(P0, &[BATTLEGROWTH, GROWTH])
            .actions(&[
                ME.casts(BATTLEGROWTH),
                ME.targets(BEARS),
                Resolve,
                ME.counters(BEARS, CounterKind::Charge, 2),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 1),
                ME.casts(GROWTH),
                ME.targets(BEARS),
                Resolve,
                ME.chooses_counter(CounterKind::Charge),
                ME.counters(BEARS, CounterKind::Charge, 3),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
            ]),
    ];

/// Sacrificing the creature of mana value 2 makes X 2, which is what the spell deals.
const SACRIFICES: &[Scenario] = &[
    Scenario::new("Nahiri's Sacrifice deals damage equal to the mana value sacrificed")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEARS, LIONS])
        .interaction(&[OTHER_BEARS])
        .battlefield(P1, &[OTHER_BEARS])
        .hand(P0, &[SACRIFICE])
        .actions(&[
            ME.casts(SACRIFICE),
            ME.picks(BEARS),
            ME.target_count(1),
            ME.targets(OTHER_BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(LIONS, 1),
            THEM.controls(OTHER_BEARS, 0),
        ]),
    // X is 2 and there are two targets, so each takes 1, which the Bears survive.
    Scenario::new("Nahiri's Sacrifice divides its damage between two creatures")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEARS])
        .interaction(&[OTHER_BEARS, BIRDS])
        .battlefield(P1, &[OTHER_BEARS, BIRDS])
        .hand(P0, &[SACRIFICE])
        .actions(&[
            ME.casts(SACRIFICE),
            ME.target_count(2),
            ME.targets(OTHER_BEARS),
            ME.targets(BIRDS),
            Resolve,
            THEM.controls(OTHER_BEARS, 1),
            THEM.controls(BIRDS, 0),
        ]),
    // The only creature makes the {R}, is tapped while the Tower's other ability makes {C}, and is
    // then sacrificed: it may be tapped for mana, and may not be sacrificed for it.
    Scenario::new("The creature sacrificed for Nahiri's Sacrifice may make its mana first")
        .interaction(&[TOWER, BIRDS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[TOWER, BIRDS])
        .battlefield(P1, &[OTHER_BEARS])
        .hand(P0, &[SACRIFICE])
        .actions(&[
            ME.casts(SACRIFICE),
            ME.target_count(1),
            ME.targets(OTHER_BEARS),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.has(Zone::Graveyard, BIRDS, 1),
            ME.controls(TOWER, 1),
        ]),
    // Underworld Breach's escape also takes three other cards from the graveyard, which there are
    // not, so passing and playing the land are all that is offered.
    Scenario::new("Nahiri's Sacrifice can't escape without three other cards to exile")
        .interaction(&[BREACH])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[BREACH, MOUNTAIN, MOUNTAIN, BEARS])
        .hand(P0, &[FOREST])
        .graveyard(P0, &[SACRIFICE])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// Lightning Spear's {2}{R} ability costs {1}{R} when it targets the Aspirant, so two lands
/// pay it, and the 3 damage kills the Aspirant.
const EQUIPMENT: &[Scenario] =
    &[
        Scenario::new("Bladegraft Aspirant makes an Equipment ability that targets it cheaper")
            .interaction(&[SPEAR])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ASPIRANT, SPEAR, MOUNTAIN, MOUNTAIN])
            .actions(&[
                // Two lands can pay only for the Aspirant, so no other target is offered.
                ME.activates(SPEAR, 1),
                Resolve,
                ME.has(Zone::Graveyard, ASPIRANT, 1),
                ME.has(Zone::Graveyard, SPEAR, 1),
            ]),
    ];

/// The second oil counter makes the token 2/1, and it is sacrificed at the end step.
const FORGED: &[Scenario] =
    &[
        Scenario::new("Urabrask's Forge makes an X/1 token and sacrifices it at the end step")
            .permanents(P0, &[Permanent::new(FORGE).counters(CounterKind::Oil, 1)])
            .library(P0, &[ISLAND])
            .library(P1, &[ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.counters(FORGE, CounterKind::Oil, 2),
                ME.token_pt(HORROR, 2, 1),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(HORROR, 0),
            ]),
    ];

/// With three poison counters on the opponent, the card in the graveyard has flashback.
const CORRUPTED: &[Scenario] =
    &[
        Scenario::new("Viral Spawning has flashback while an opponent is corrupted")
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .graveyard(P0, &[SPAWNING])
            .player_counters(
                P1,
                &[vellum_scenario::Counters {
                    kind: CounterKind::Poison,
                    count: 3,
                }],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SPAWNING,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.controls("Phyrexian Beast Token", 1),
                ME.has(Zone::Exile, SPAWNING, 1),
            ]),
    ];

/// X 5 lets both chosen cards enter the battlefield; X 1 puts them into the hand.
const TWILIGHTS: &[Scenario] = &[
    Scenario::new("Green Sun's Twilight with X 5 puts the chosen cards onto the battlefield")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[TWILIGHT])
        .library(P0, &[BEARS, LIONS, PLAINS, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(TWILIGHT),
            ME.x(5),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.yes(),
            ME.picks(PLAINS),
            ME.yes(),
            ME.controls(BEARS, 1),
            ME.controls(PLAINS, 1),
        ]),
    Scenario::new("Green Sun's Twilight with X 1 puts the chosen cards into the hand")
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[TWILIGHT])
        .library(P0, &[BEARS, PLAINS])
        .actions(&[
            ME.casts(TWILIGHT),
            ME.x(1),
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GAUNTLET, COUNTERS),
    (SACRIFICE, SACRIFICES),
    (ASPIRANT, EQUIPMENT),
    (FORGE, FORGED),
    (SPAWNING, CORRUPTED),
    (TWILIGHT, TWILIGHTS),
];
