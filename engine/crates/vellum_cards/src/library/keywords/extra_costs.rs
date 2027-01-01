//! Additional and alternative casting costs and modal variants
//! ([CR 702](https://yawgatog.com/resources/magic-rules/#R702)).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DISCOVERY: &str = names::COASTAL_DISCOVERY;
const AWAKEN_CAST: Action = Action::Cast {
    player: P0,
    card: DISCOVERY,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Awaken ([CR 702.113](https://yawgatog.com/resources/magic-rules/#R702113)).
pub const AWAKEN: &[Scenario] = &[
    Scenario::new("Coastal Discovery draws two without asking for a land at its ordinary price")
        .hand(P0, &[DISCOVERY])
        .library(P0, &[names::FOREST; 3])
        .battlefield(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(DISCOVERY),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 2),
            ME.creature(names::ISLAND, false),
        ]),
    Scenario::new("Coastal Discovery draws two and awakens a tapped Forest")
        .hand(P0, &[DISCOVERY])
        .library(P0, &[names::PLAINS; 3])
        .battlefield(P0, &[names::ISLAND; 6])
        .permanents(P0, &[Permanent::new(names::FOREST).tapped()])
        .actions(&[
            AWAKEN_CAST,
            ME.targets(names::FOREST),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
            ME.tapped(names::FOREST, 1),
            ME.counters(names::FOREST, CounterKind::PlusOne, 4),
            ME.pt(names::FOREST, 4, 4),
            ME.has_subtype(names::FOREST, vellum_engine::card::Subtype::Elemental, true),
            ME.has_subtype(names::FOREST, vellum_engine::card::Subtype::Forest, true),
        ]),
    Scenario::new("Coastal Discovery draws two and awakens a tapped Dryad Arbor")
        .interaction(&[names::DRYAD_ARBOR])
        .hand(P0, &[DISCOVERY])
        .library(P0, &[names::PLAINS; 3])
        .battlefield(P0, &[names::ISLAND; 6])
        .permanents(P0, &[Permanent::new(names::DRYAD_ARBOR).tapped()])
        .actions(&[
            AWAKEN_CAST,
            ME.targets(names::DRYAD_ARBOR),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
            ME.tapped(names::DRYAD_ARBOR, 1),
            ME.counters(names::DRYAD_ARBOR, CounterKind::PlusOne, 4),
            ME.has_subtype(
                names::DRYAD_ARBOR,
                vellum_engine::card::Subtype::Dryad,
                true,
            ),
            ME.pt(names::DRYAD_ARBOR, 4, 4),
            ME.has_subtype(
                names::DRYAD_ARBOR,
                vellum_engine::card::Subtype::Elemental,
                true,
            ),
            ME.has_subtype(
                names::DRYAD_ARBOR,
                vellum_engine::card::Subtype::Forest,
                true,
            ),
        ]),
    Scenario::new("A land paying for awaken leaves before Coastal Discovery resolves")
        .interaction(&[names::BOOMERANG])
        .hand(P0, &[DISCOVERY])
        .library(P0, &[names::PLAINS; 3])
        .battlefield(P0, &[names::ISLAND; 5])
        .permanents(P0, &[Permanent::new(names::FOREST)])
        .hand(P1, &[names::BOOMERANG])
        .battlefield(P1, &[names::ISLAND; 2])
        .actions(&[
            AWAKEN_CAST,
            ME.targets(names::FOREST),
            ME.tapped(names::FOREST, 1),
            THEM.casts(names::BOOMERANG),
            THEM.targets(names::FOREST),
            // Boomerang resolves, and Coastal Discovery then leaves with no legal target
            // (see CR 608.2b).
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Hand, names::PLAINS, 0),
            ME.has(Zone::Graveyard, DISCOVERY, 1),
        ]),
];

/// Splice onto Arcane ([CR 702.47](https://yawgatog.com/resources/magic-rules/#R70247)):
/// revealing Through the Breach from hand and paying {2}{R}{R} as Glacial Ray is cast adds
/// its text to Glacial Ray while keeping Through the Breach in hand.
pub const SPLICE: &[Scenario] =
    &[
        Scenario::new("Splice: Through the Breach spliced onto Glacial Ray puts a creature in")
            .interaction(&[names::GLACIAL_RAY])
            .battlefield(P0, &[names::MOUNTAIN; 8])
            .hand(
                P0,
                &[
                    names::THROUGH_THE_BREACH,
                    names::GLACIAL_RAY,
                    props::VANILLA.card,
                ],
            )
            .battlefield(P1, &[props::GREEN_CREATURE.card])
            .actions(&[
                ME.casts(names::GLACIAL_RAY),
                ME.picks_up_to(names::THROUGH_THE_BREACH),
                ME.targets(props::GREEN_CREATURE.card),
                Resolve,
                ME.picks_up_to(props::VANILLA.card),
                ME.controls(props::VANILLA.card, 1),
                ME.has(Zone::Hand, names::THROUGH_THE_BREACH, 1),
                THEM.controls(props::GREEN_CREATURE.card, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            ]),
    ];

/// An Arcane spell can carry more than one spliced card, with the added targets and effects
/// in the order chosen for the splice. The spliced cards stay in hand.
const MULTIPLE_SPLICES: Scenario =
    Scenario::new("Splice: three cards add their effects to Reach Through Mists")
        .battlefield(P0, &[names::ISLAND; 8])
        .permanents(P0, &[vellum_scenario::Permanent::new(names::MOUNTAIN)])
        .hand(
            P0,
            &[
                names::REACH_THROUGH_MISTS,
                names::CONSUMING_VORTEX,
                names::DAMPEN_THOUGHT,
                names::DESPERATE_RITUAL,
            ],
        )
        .battlefield(P1, &[props::GREEN_CREATURE.card, props::VANILLA.card])
        .library(P1, &[names::FOREST; 5])
        .actions(&[
            ME.casts(names::REACH_THROUGH_MISTS),
            ME.picks_up_to(names::CONSUMING_VORTEX),
            ME.picks_up_to(names::DAMPEN_THOUGHT),
            ME.picks_up_to(names::DESPERATE_RITUAL),
            ME.targets(props::GREEN_CREATURE.card),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Hand, props::GREEN_CREATURE.card, 1),
            THEM.has_cards(Zone::Graveyard, 4),
            ME.mana(vellum_engine::card::ManaColor::Red, 3),
            ME.has(Zone::Hand, names::CONSUMING_VORTEX, 1),
            ME.has(Zone::Hand, names::DAMPEN_THOUGHT, 1),
            ME.has(Zone::Hand, names::DESPERATE_RITUAL, 1),
        ]);

/// Spree ([CR 702.172](https://yawgatog.com/resources/magic-rules/#R702172)): paying {U} plus
/// the additional costs {3} and {2} for two chosen modes resolves both in order.
pub const SPREE: &[Scenario] =
    &[
        Scenario::new("Spree: Three Steps Ahead copies a creature and loots")
            .hand(P0, &[names::THREE_STEPS_AHEAD])
            .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    props::VANILLA.card,
                ],
            )
            .actions(&[
                ME.casts(names::THREE_STEPS_AHEAD),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                ME.controls(props::VANILLA.card, 2),
                ME.has_cards(Zone::Hand, 1),
                ME.tapped(names::ISLAND, 6),
            ]),
    ];

/// Bargain ([CR 702.166](https://yawgatog.com/resources/magic-rules/#R702166)): sacrificing
/// Mishra's Bauble as Beseech the Mirror is cast allows casting the exiled card without paying
/// its mana cost.
pub const BARGAIN: &[Scenario] = &[Scenario::new(
    "Bargain: Beseech the Mirror sacrifices an artifact and casts the found card for free",
)
.interaction(&[names::LIGHTNING_BOLT, names::MISHRAS_BAUBLE])
.battlefield(
    P0,
    &[
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::MISHRAS_BAUBLE,
    ],
)
.hand(P0, &[names::BESEECH_THE_MIRROR])
.library(P0, &[names::LIGHTNING_BOLT, names::SWAMP])
.actions(&[
    Action::Cast {
        player: P0,
        card: names::BESEECH_THE_MIRROR,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    Resolve,
    ME.picks(names::LIGHTNING_BOLT),
    ME.chooses(DecisionKind::CastOffer, names::LIGHTNING_BOLT),
    ME.targets_player(THEM),
    stack(1),
    Resolve,
    THEM.life(17),
    ME.has(Zone::Hand, names::LIGHTNING_BOLT, 0),
    ME.has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
    ME.has(Zone::Graveyard, names::MISHRAS_BAUBLE, 1),
])];

/// `player` casts `card`, bargained.
const fn bargained(player: Seat, card: &'static str) -> Action {
    Action::Cast {
        player,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// "This spell costs {2} less to cast if it's bargained." The caster chooses to bargain before
/// the total cost is found ([CR 601.2f]), so the choice pays for itself.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const BARGAINED_FOR_LESS: &[Scenario] = &[
    Scenario::new("Hamlet Glutton costs {3}{G}{G} when it is bargained")
        .interaction(&[names::MISHRAS_BAUBLE])
        .battlefield(P0, &[names::FOREST; 5])
        .permanents(P0, &[Permanent::new(names::MISHRAS_BAUBLE)])
        .hand(P0, &[names::HAMLET_GLUTTON])
        .actions(&[
            bargained(P0, names::HAMLET_GLUTTON),
            ME.tapped(names::FOREST, 5),
            ME.has(Zone::Graveyard, names::MISHRAS_BAUBLE, 1),
            Resolve,
            Resolve,
            ME.life(23),
            ME.controls(names::HAMLET_GLUTTON, 1),
        ]),
    Scenario::new("Hamlet Glutton costs {5}{G}{G} when it isn't bargained")
        .interaction(&[names::MISHRAS_BAUBLE])
        .battlefield(P0, &[names::FOREST; 7])
        .permanents(P0, &[Permanent::new(names::MISHRAS_BAUBLE)])
        .hand(P0, &[names::HAMLET_GLUTTON])
        .actions(&[
            ME.casts(names::HAMLET_GLUTTON),
            ME.tapped(names::FOREST, 7),
            ME.controls(names::MISHRAS_BAUBLE, 1),
        ]),
];

/// Ice Out costs {1} less when it is bargained.
pub const COUNTERED_FOR_LESS: &[Scenario] =
    &[
        Scenario::new("Ice Out costs {U}{U} when it is bargained and counters the spell")
            .interaction(&[names::MISHRAS_BAUBLE, names::LIGHTNING_BOLT])
            .battlefield(P0, &[names::MOUNTAIN])
            // The land to play stops the game in P0's main phase once the stack is empty.
            .hand(P0, &[names::LIGHTNING_BOLT, names::MOUNTAIN])
            .battlefield(P1, &[names::ISLAND, names::ISLAND, names::MISHRAS_BAUBLE])
            .hand(P1, &[names::ICE_OUT])
            .actions(&[
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                bargained(P1, names::ICE_OUT),
                THEM.tapped(names::ISLAND, 2),
                // Neither player can respond, so it resolves at once.
                stack(0),
                THEM.life(20),
                ME.has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
            ]),
    ];

/// Johann's Stopgap costs {2} less when it is bargained.
pub const RETURNED_FOR_LESS: &[Scenario] =
    &[
        Scenario::new("Johann's Stopgap costs {1}{U} when it is bargained")
            .interaction(&[names::MISHRAS_BAUBLE])
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::MISHRAS_BAUBLE])
            .battlefield(P1, &[props::VANILLA.card])
            .hand(P0, &[names::JOHANNS_STOPGAP])
            .library(P0, &[names::PLAINS, names::PLAINS])
            .actions(&[
                bargained(P0, names::JOHANNS_STOPGAP),
                ME.targets(props::VANILLA.card),
                ME.tapped(names::ISLAND, 2),
                ME.has(Zone::Graveyard, names::MISHRAS_BAUBLE, 1),
                Resolve,
                THEM.has(Zone::Hand, props::VANILLA.card, 1),
                ME.has(Zone::Hand, names::PLAINS, 1),
            ]),
    ];

/// Emerge ([CR 702.119](https://yawgatog.com/resources/magic-rules/#R702119)): sacrificing
/// Currency Converter (mana value 1) reduces Crabomination's {5}{B}{B} emerge cost to {4}{B}{B}.
pub const EMERGE: &[Scenario] = &[Scenario::new(
    "Emerge: Crabomination sacrifices an artifact to reduce its cost by the artifact's mana value",
)
.interaction(&[names::CURRENCY_CONVERTER])
.battlefield(
    P0,
    &[
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::CURRENCY_CONVERTER,
    ],
)
.hand(P0, &[names::CRABOMINATION])
.actions(&[
    Action::Cast {
        player: P0,
        card: names::CRABOMINATION,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    ME.has(Zone::Graveyard, names::CURRENCY_CONVERTER, 1),
    ME.tapped(names::SWAMP, 6),
    Resolve,
    ME.controls(names::CRABOMINATION, 1),
    Resolve,
    THEM.has(Zone::Exile, names::ISLAND, 1),
])];

/// Offering ([CR 702.48](https://yawgatog.com/resources/magic-rules/#R70248)): a sacrificed Goblin's
/// mana cost comes off Patron of the Akki's {4}{R}{R}, and lets it be cast on another player's turn.
/// Black mana that the cost lacks reduces its generic mana.
pub const OFFERING: &[Scenario] = &[
    Scenario::new("Offering: Patron of the Akki is cast on the opponent's turn for a Goblin less")
        .interaction(&[names::GOBLIN_COHORT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .permanents(P0, &[Permanent::new(names::GOBLIN_COHORT)])
        .hand(P0, &[names::PATRON_OF_THE_AKKI])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Action::Cast {
                player: P0,
                card: names::PATRON_OF_THE_AKKI,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.has(Zone::Graveyard, names::GOBLIN_COHORT, 1),
            ME.tapped(names::MOUNTAIN, 5),
            Resolve,
            ME.controls(names::PATRON_OF_THE_AKKI, 1),
        ]),
    Scenario::new("Offering: a black permanent's mana cost reduces only generic mana")
        .interaction(&[names::GHOSTLY_CHANGELING])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .permanents(P0, &[Permanent::new(names::GHOSTLY_CHANGELING)])
        .hand(P0, &[names::PATRON_OF_THE_AKKI])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::PATRON_OF_THE_AKKI,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.has(Zone::Graveyard, names::GHOSTLY_CHANGELING, 1),
            ME.tapped(names::MOUNTAIN, 3),
            Resolve,
            ME.controls(names::PATRON_OF_THE_AKKI, 1),
        ]),
];

/// Buyback ([CR 702.27](https://yawgatog.com/resources/magic-rules/#R70227)): paying an
/// additional {3} puts Capsize into its owner's hand instead of the graveyard as it resolves.
pub const BUYBACK: &[Scenario] = &[
    Scenario::new("Buyback: Capsize bounces a permanent and returns to its owner's hand")
        .hand(P0, &[names::CAPSIZE])
        .battlefield(P0, &[names::ISLAND; 6])
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::CAPSIZE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(props::VANILLA.card),
            Resolve,
            THEM.controls(props::VANILLA.card, 0),
            THEM.has(Zone::Hand, props::VANILLA.card, 1),
            ME.has(Zone::Hand, names::CAPSIZE, 1),
            ME.has(Zone::Graveyard, names::CAPSIZE, 0),
            ME.tapped(names::ISLAND, 6),
        ]),
    // CR 616.1: Rest in Peace replaces the same move to the graveyard.
    Scenario::new("Buyback: Capsize is exiled if its controller chooses Rest in Peace")
        .interaction(&[names::REST_IN_PEACE])
        .hand(P0, &[names::CAPSIZE])
        .battlefield(P0, &[names::ISLAND; 6])
        .battlefield(P1, &[props::VANILLA.card, names::REST_IN_PEACE])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::CAPSIZE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.picks(names::REST_IN_PEACE),
            ME.has(Zone::Exile, names::CAPSIZE, 1),
            ME.has(Zone::Hand, names::CAPSIZE, 0),
        ]),
];

/// Entwine ([CR 702.42](https://yawgatog.com/resources/magic-rules/#R70242)): paying an
/// additional {2} chooses both modes of Tooth and Nail.
pub const ENTWINE: &[Scenario] = &[Scenario::new(
    "Entwine: Tooth and Nail searches for two creatures and puts them onto the battlefield",
)
.hand(P0, &[names::TOOTH_AND_NAIL])
.library(
    P0,
    &[props::VANILLA.card, props::VANILLA.card, names::ISLAND],
)
.battlefield(P0, &[names::FOREST; 9])
.actions(&[
    Action::Cast {
        player: P0,
        card: names::TOOTH_AND_NAIL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    Resolve,
    ME.picks_up_to(props::VANILLA.card),
    ME.picks_up_to(props::VANILLA.card),
    ME.picks_up_to(props::VANILLA.card),
    ME.picks_up_to(props::VANILLA.card),
    ME.controls(props::VANILLA.card, 2),
    ME.has(Zone::Hand, props::VANILLA.card, 0),
    ME.tapped(names::FOREST, 9),
])];

/// Multikicker ([CR 702.33c](https://yawgatog.com/resources/magic-rules/#R70233c)): paying {2}
/// twice as Everflowing Chalice is cast enters with two charge counters and taps for {C}{C}.
pub const MULTIKICKER: &[Scenario] = &[Scenario::new(
    "Multikicker: Everflowing Chalice kicked twice enters with two charge counters and taps for {C}{C}",
)
.hand(P0, &[names::EVERFLOWING_CHALICE, props::EQUIPMENT.card])
.battlefield(P0, &[names::ISLAND; 4])
.actions(&[
    Action::Cast {
        player: P0,
        card: names::EVERFLOWING_CHALICE,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    },
    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
    Resolve,
    ME.counters(names::EVERFLOWING_CHALICE, CounterKind::Charge, 2),
    ME.casts(props::EQUIPMENT.card),
    ME.tapped(names::EVERFLOWING_CHALICE, 1),
])];

/// Casualty ([CR 702.153](https://yawgatog.com/resources/magic-rules/#R702153)): sacrificing a
/// creature with power 1 or greater copies A Little Chat, so both the copy and original resolve.
pub const CASUALTY: &[Scenario] =
    &[
        Scenario::new(
            "Casualty: A Little Chat sacrifices a creature to copy the spell so both dig",
        )
        .battlefield(P0, &[names::ISLAND, names::ISLAND, props::VANILLA.card])
        .hand(P0, &[names::A_LITTLE_CHAT])
        .library(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::FOREST,
                names::MOUNTAIN,
                names::ISLAND,
            ],
        )
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::A_LITTLE_CHAT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.picks(names::PLAINS),
            ME.has(Zone::Hand, names::PLAINS, 1),
            stack(1),
            Resolve,
            ME.picks(names::FOREST),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.library_top(&[names::ISLAND]),
            ME.has(Zone::Library, names::SWAMP, 1),
            ME.has(Zone::Library, names::MOUNTAIN, 1),
        ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::COASTAL_DISCOVERY, AWAKEN),
    (names::THROUGH_THE_BREACH, SPLICE),
    (
        names::CONSUMING_VORTEX,
        &[MULTIPLE_SPLICES.interaction(&[
            names::REACH_THROUGH_MISTS,
            names::DAMPEN_THOUGHT,
            names::DESPERATE_RITUAL,
        ])],
    ),
    (
        names::DAMPEN_THOUGHT,
        &[MULTIPLE_SPLICES.interaction(&[
            names::REACH_THROUGH_MISTS,
            names::CONSUMING_VORTEX,
            names::DESPERATE_RITUAL,
        ])],
    ),
    (
        names::DESPERATE_RITUAL,
        &[MULTIPLE_SPLICES.interaction(&[
            names::REACH_THROUGH_MISTS,
            names::CONSUMING_VORTEX,
            names::DAMPEN_THOUGHT,
        ])],
    ),
    (names::THREE_STEPS_AHEAD, SPREE),
    (names::BESEECH_THE_MIRROR, BARGAIN),
    (names::HAMLET_GLUTTON, BARGAINED_FOR_LESS),
    (names::ICE_OUT, COUNTERED_FOR_LESS),
    (names::JOHANNS_STOPGAP, RETURNED_FOR_LESS),
    (names::CRABOMINATION, EMERGE),
    (names::PATRON_OF_THE_AKKI, OFFERING),
    (names::CAPSIZE, BUYBACK),
    (names::TOOTH_AND_NAIL, ENTWINE),
    (names::EVERFLOWING_CHALICE, MULTIKICKER),
    (names::A_LITTLE_CHAT, CASUALTY),
];
