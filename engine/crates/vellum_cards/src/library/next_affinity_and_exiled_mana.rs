//! Affinity that an effect gives to the next spell of a kind ([CR 702.41a]), and mana whose amount
//! is counted from a creature exiled to make it, or which pays only for some things ([CR 106.6]):
//! "Some spells or abilities that produce mana restrict how that mana can be spent".
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
//! [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a

use vellum_engine::card::Colors;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const DON_AND_RAPH: &str = names::DON_RAPH_HARD_SCIENCE;
const DIVINATION: &str = names::DIVINATION;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// The artifacts are counted as the spell is cast. The artifact creature spell cast after the
/// attack is no noncreature spell, so it leaves the affinity, and once it is on the battlefield it
/// counts: Divination costs {1}{U}.
const NEXT_NONCREATURE_SPELL: &[Scenario] =
    &[
        Scenario::new(
            "An artifact that arrives after the attack lowers the next noncreature spell",
        )
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[DON_AND_RAPH, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P0, &[THOPTER, DIVINATION])
        .library(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DON_AND_RAPH),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(THOPTER),
            Resolve,
            ME.casts(DIVINATION),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 2),
        ]),
    ];

const FOOD_CHAIN: &str = names::FOOD_CHAIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;

const EXILED_FOR_MANA: &[Scenario] = &[
    // Four mana, 1 plus the mana value of 3, is two creature spells of {1}{G}.
    Scenario::new("A creature of mana value 3 exiled to Food Chain makes four mana of one color")
        .battlefield(P0, &[FOOD_CHAIN, FLIER])
        .hand(P0, &[BEARS, BEARS])
        .actions(&[
            ME.activates(FOOD_CHAIN, 0),
            ME.chooses_color(Colors::GREEN),
            ME.has(Zone::Exile, FLIER, 1),
            ME.casts(BEARS),
            Resolve,
            ME.casts(BEARS),
            // Food Chain could exile the first one: paying from the pool is a choice.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.controls(BEARS, 2),
        ]),
    // See CR 202.3e: X is 0 anywhere but on the stack, so the Ballista's mana value is 0.
    Scenario::new("Food Chain counts X as 0 in the mana value of the exiled creature")
        .interaction(&[names::WALKING_BALLISTA])
        .battlefield(
            P0,
            &[FOOD_CHAIN, names::FOREST, names::FOREST, names::FOREST],
        )
        .hand(P0, &[names::WALKING_BALLISTA, BEARS])
        .actions(&[
            ME.casts(names::WALKING_BALLISTA),
            ME.x(1),
            Resolve,
            ME.activates(FOOD_CHAIN, 0),
            ME.chooses_color(Colors::GREEN),
            ME.has(Zone::Exile, names::WALKING_BALLISTA, 1),
            // It makes one mana, so the Bears need the second Forest's too.
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(names::FOREST, 3),
        ]),
];

const PUNKS: &str = names::PURPLE_DRAGON_PUNKS;
const EQUIPMENT: &str = props::EQUIPMENT.card;

const ARTIFACTS_AND_ABILITIES: &[Scenario] =
    &[
        Scenario::new("The Punks' mana casts an artifact and activates an ability")
            .battlefield(P0, &[PUNKS, PUNKS, FLIER])
            .hand(P0, &[EQUIPMENT])
            .actions(&[
                ME.casts(EQUIPMENT),
                Resolve,
                ME.activates(EQUIPMENT, 1),
                ME.targets(FLIER),
                Resolve,
                ME.pt(FLIER, 4, 2),
                ME.tapped(PUNKS, 2),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DON_AND_RAPH, NEXT_NONCREATURE_SPELL),
    (FOOD_CHAIN, EXILED_FOR_MANA),
    (PUNKS, ARTIFACTS_AND_ABILITIES),
];
