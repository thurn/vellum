//! A payment of any amount of life, a move of a counter of any kind, a look whose second pick
//! waits on the first, reinforce, afterlife and "attacks an opponent".

use vellum_card::{Castings, CounterKind, FaceIx, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Resolve, THEM, advance_to};

use crate::names;

const NECRO: &str = names::NECRODOMINANCE;
const GROUNDS: &str = names::NESTING_GROUNDS;
const GENESIS: &str = names::PLANAR_GENESIS;
const STRIKE: &str = names::FOWL_STRIKE;
const INDEBTED: &str = names::INDEBTED_SPIRIT;
const KAALIA: &str = names::KAALIA_OF_THE_VAST;
const ANGEL: &str = names::SERRA_ANGEL;
const BEARS: &str = names::GRIZZLY_BEARS;
const MURDER: &str = names::MURDER;
const SPIRIT: &str = "Spirit Token";

/// P0 casts Indebted Spirit for its bestow cost.
const BESTOWED: Action = Action::Cast {
    player: P0,
    card: INDEBTED,
    face: FaceIx::BESTOWED,
    costs: Castings::only(0),
};

/// "Pay any amount of life" ([CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)):
/// the player loses that much and draws that many.
pub const PAY_LIFE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Necrodominance draws as many cards as the life paid")
        .battlefield(P0, &[NECRO])
        .library(P0, &[names::PLAINS; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
            ME.life(17),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Necrodominance draws nothing when no life is paid")
        .battlefield(P0, &[NECRO])
        .library(P0, &[names::PLAINS; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.life(20),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "Move a counter" ([CR 122.5](https://yawgatog.com/resources/magic-rules/#R1225)), of the
/// kind its controller chooses among those the first permanent has.
pub const MOVE_COUNTER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Nesting Grounds moves the chosen kind of counter")
            .interaction(&[STRIKE])
            .hand(P0, &[STRIKE])
            .battlefield(
                P0,
                &[
                    GROUNDS,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::PLAINS,
                    names::ORNITHOPTER,
                ],
            )
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::Charge, 1)],
            )
            .actions(&[
                ME.activates(STRIKE, 1),
                ME.targets(BEARS),
                Resolve,
                ME.activates(GROUNDS, 1),
                ME.targets(BEARS),
                ME.targets(names::ORNITHOPTER),
                Resolve,
                ME.removes_counter(CounterKind::Charge),
                ME.counters(BEARS, CounterKind::PlusOne, 2),
                ME.counters(BEARS, CounterKind::Charge, 0),
                ME.counters(names::ORNITHOPTER, CounterKind::Charge, 1),
            ]),
    ];

/// "If you don't" after a choice that may take nothing
/// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)).
pub const CHOOSE_ELSE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Planar Genesis puts a land onto the battlefield tapped and no card in hand")
        .hand(P0, &[GENESIS])
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .library(
            P0,
            &[BEARS, names::MOUNTAIN, names::ORNITHOPTER, names::PLAINS],
        )
        .actions(&[
            ME.casts(GENESIS),
            Resolve,
            ME.yes(),
            ME.picks(names::MOUNTAIN),
            ME.has(Zone::Battlefield, names::MOUNTAIN, 1),
            ME.tapped(names::MOUNTAIN, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Planar Genesis with no land found puts a card into the hand")
        .hand(P0, &[GENESIS])
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .library(P0, &[BEARS, ANGEL, names::ORNITHOPTER, BEARS])
        .actions(&[
            ME.casts(GENESIS),
            Resolve,
            ME.picks(ANGEL),
            ME.has(Zone::Hand, ANGEL, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// Reinforce ([CR 702.77a](https://yawgatog.com/resources/magic-rules/#R70277a)).
pub const REINFORCE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Reinforce discards Fowl Strike to put two counters on a creature")
            .hand(P0, &[STRIKE])
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    BEARS,
                    names::ORNITHOPTER,
                ],
            )
            .actions(&[
                ME.activates(STRIKE, 1),
                ME.targets(BEARS),
                ME.has(Zone::Graveyard, STRIKE, 1),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 2),
            ]),
    ];

/// Afterlife ([CR 702.135a](https://yawgatog.com/resources/magic-rules/#R702135a)), printed
/// and granted.
pub const AFTERLIFE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Indebted Spirit leaves a Spirit behind")
        .interaction(&[MURDER])
        .hand(P0, &[MURDER])
        .battlefield(
            P0,
            &[
                INDEBTED,
                names::ORNITHOPTER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .actions(&[
            ME.casts(MURDER),
            ME.targets(INDEBTED),
            Resolve,
            Resolve,
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("A creature enchanted by Indebted Spirit leaves a Spirit behind")
        .interaction(&[MURDER])
        .hand(P0, &[INDEBTED, MURDER])
        .battlefield(
            P0,
            &[
                BEARS,
                names::ORNITHOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .actions(&[
            BESTOWED,
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.controls(SPIRIT, 1),
            ME.controls(INDEBTED, 1),
        ]),
];

/// "Whenever this attacks an opponent"
/// ([CR 508.3a](https://yawgatog.com/resources/magic-rules/#R5083a)).
pub const ATTACKS_AN_OPPONENT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Kaalia puts an Angel onto the battlefield attacking the opponent attacked")
            .hand(P0, &[ANGEL])
            .battlefield(P0, &[KAALIA])
            .actions(&[
                ME.attacks_with(KAALIA),
                Resolve,
                ME.picks_up_to(ANGEL),
                ME.has(Zone::Battlefield, ANGEL, 1),
                ME.tapped(ANGEL, 1),
                // Both attackers connect with the opponent: 2 from Kaalia and 4 from the Angel.
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NECRO, PAY_LIFE_SCENARIOS),
    (GROUNDS, MOVE_COUNTER_SCENARIOS),
    (GENESIS, CHOOSE_ELSE_SCENARIOS),
    (STRIKE, REINFORCE_SCENARIOS),
    (INDEBTED, AFTERLIFE_SCENARIOS),
    (KAALIA, ATTACKS_AN_OPPONENT_SCENARIOS),
];
