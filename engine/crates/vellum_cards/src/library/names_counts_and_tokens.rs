//! What a card reads of permanents beside itself: the names that no player may cast or play
//! ([`vellum_card::Named::OfPermanent`]), how many lands each player controls
//! ([`vellum_card::Filter::ControllerHasAtMost`]), the tokens created with a permanent
//! ([`vellum_card::Filter::CreatedWithThis`]) and the permanents with fading
//! ([`vellum_card::Filter::HasFading`]).

use vellum_card::{CounterKind, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::POD;
use crate::{names, props};

const MARKET: &str = names::CORNERED_MARKET;
const PRAYERS: &str = names::SHELTERING_PRAYERS;
const DUAL: &str = names::DUAL_NATURE;
const INHIBITOR: &str = names::PARALLAX_INHIBITOR;
const BEARS: &str = props::GREEN_CREATURE.card;
const NONBASIC: &str = props::NONBASIC_LAND.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const NATURALIZE: &str = names::NATURALIZE;
/// "As an additional cost to cast this spell, sacrifice a creature. Draw two cards."
const RITES: &str = names::VILLAGE_RITES;
const STONE_RAIN: &str = names::STONE_RAIN;
/// "Enchanted creature ... is a ... Citizen creature with base power and toughness 1/1 named
/// Legitimate Businessperson."
const WITNESS: &str = names::WITNESS_PROTECTION;
/// "All creatures get -1/-1 until end of turn."
const NAUSEA: &str = names::NAUSEA;
/// "Create a token that's a copy of target creature you control."
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const CLONE: &str = names::CLONE;
/// "Untap all creatures and gain control of them until end of turn. They gain haste until end of
/// turn."
const STEAL: &str = names::INSURRECTION;
/// A creature with morph {1}{R}{R}.
const MORPH: &str = names::BATTERING_CRAGHORN;
/// Fading 5.
const WAVE: &str = names::PARALLAX_WAVE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const MAIN: TurnStep = TurnStep::PrecombatMain;

/// P0 has Cornered Market.
const MARKETS: Scenario = Scenario::new("start")
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

/// The names of nontoken permanents that anyone controls stop spells and nonbasic lands of every
/// player.
pub const NAMES: &[Scenario] = &[
    MARKETS
        .titled("Cornered Market stops a creature spell with the name of an opponent's creature")
        .battlefield(P0, &[MARKET, FOREST, FOREST])
        .hand(P0, &[BEARS, PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            // P0 may pass or play the Plains.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    MARKETS
        .titled("Cornered Market stops its controller's opponent too")
        .battlefield(P0, &[MARKET, BEARS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, MAIN),
            // P1 may pass or play the Island they drew.
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    MARKETS
        .titled("Cornered Market lets a spell be cast once the permanent has left")
        .interaction(&[BOLT])
        .battlefield(P0, &[MARKET, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[BEARS, BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    MARKETS
        .titled("Cornered Market reads no name of a token")
        .interaction(&[COUNTERPART, BOLT])
        .battlefield(
            P0,
            &[
                MARKET, ISLAND, ISLAND, ISLAND, MOUNTAIN, FOREST, FOREST, BEARS,
            ],
        )
        .hand(P0, &[COUNTERPART, BOLT, BEARS])
        .actions(&[
            ME.casts(COUNTERPART),
            Resolve,
            ME.controls(BEARS, 2),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 2),
        ]),
    MARKETS
        .titled("Cornered Market lets two spells of one name wait on the stack")
        .interaction(&[BOLT])
        .battlefield(P0, &[MARKET, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
    MARKETS
        .titled("Cornered Market stops nonbasic lands and no basic ones")
        .battlefield(P0, &[MARKET, FOREST, NONBASIC])
        .hand(P0, &[NONBASIC, FOREST])
        .actions(&[
            // P0 may pass or play the Forest.
            ME.deciding(DecisionKind::Priority, 2),
            ME.plays(FOREST),
            ME.controls(FOREST, 2),
        ]),
    MARKETS
        .titled("Cornered Market reads no name of a face-down creature")
        .interaction(&[MORPH])
        .battlefield(
            P0,
            &[
                MARKET, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[MORPH, MORPH])
        .actions(&[
            ME.casts_face(MORPH, FaceIx::DOWN),
            Resolve,
            ME.casts(MORPH),
            Resolve,
            ME.controls(MORPH, 2),
            ME.face_down(MORPH, 1),
        ]),
    MARKETS
        .titled("Cornered Market stops an opponent's nonbasic land")
        .battlefield(P0, &[MARKET, NONBASIC])
        .hand(P1, &[NONBASIC, FOREST])
        .library(P1, &[FOREST; 4])
        .actions(&[
            advance_to(2, MAIN),
            // P1 may pass or play a Forest.
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
];

/// Each player's lands are counted apart, and only the basic ones have shroud.
pub const COUNTS: &[Scenario] = &[
    Scenario::new("Sheltering Prayers counts each player's lands apart")
        .interaction(&[STONE_RAIN])
        .battlefield(P0, &[PRAYERS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[STONE_RAIN])
        .battlefield(P1, &[FOREST, FOREST, FOREST, NONBASIC])
        .actions(&[
            ME.casts(STONE_RAIN),
            // P1's Forests, all alike, and Tundra, and none of the Mountains.
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(NONBASIC),
            Resolve,
            THEM.has(Zone::Graveyard, NONBASIC, 1),
        ]),
    Scenario::new("Sheltering Prayers counts nonbasic lands and gives them no shroud")
        .interaction(&[STONE_RAIN])
        .battlefield(P0, &[PRAYERS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[STONE_RAIN])
        .battlefield(P1, &[FOREST, FOREST, NONBASIC])
        .actions(&[
            ME.casts(STONE_RAIN),
            // P0's Mountains, all alike, and P1's Tundra, and none of the Forests.
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(NONBASIC),
            Resolve,
            THEM.controls(NONBASIC, 0),
            THEM.controls(FOREST, 2),
        ]),
    Scenario::new("Sheltering Prayers' shroud ends at once with the fourth land")
        .interaction(&[STONE_RAIN])
        .battlefield(P0, &[PRAYERS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[STONE_RAIN, FOREST])
        .battlefield(P1, &[FOREST])
        .actions(&[
            // No land can be the target.
            ME.deciding(DecisionKind::Priority, 2),
            ME.plays(FOREST),
            ME.casts(STONE_RAIN),
            // P0's Mountains, all alike, and Forest, and not P1's Forest.
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(MOUNTAIN),
            Resolve,
            ME.controls(MOUNTAIN, 2),
        ]),
];

/// Of two opponents, only those with few enough lands have lands with shroud.
pub const COUNTS_IN_A_POD: &[Scenario] = &[POD
    .titled("Sheltering Prayers counts the lands of each of two opponents")
    .interaction(&[
        STONE_RAIN,
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .battlefield(P0, &[PRAYERS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[STONE_RAIN])
    .battlefield(P1, &[FOREST, FOREST, FOREST, NONBASIC])
    .battlefield(P2, &[ISLAND, ISLAND, ISLAND])
    .actions(&[
        ME.casts(STONE_RAIN),
        // P1's lands alone, whose Forests are all alike.
        ME.deciding(DecisionKind::Target, 2),
        ME.targets(FOREST),
        Resolve,
        Player(P1).controls(FOREST, 2),
        Player(P2).controls(ISLAND, 3),
    ])];

/// P0 has Dual Nature.
const DUALS: Scenario = Scenario::new("start")
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

/// The copies, whose they are, and what exiles them.
pub const TOKENS: &[Scenario] = &[
    DUALS
        .titled("Dual Nature gives the token to the creature's controller")
        .battlefield(P0, &[DUAL])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(2, MAIN),
            THEM.casts(BEARS),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 2),
            ME.controls(BEARS, 0),
        ]),
    DUALS
        .titled("Dual Nature exiles each token with the name of a creature that left")
        .interaction(&[COUNTERPART, BOLT])
        .battlefield(P0, &[DUAL, BEARS, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[COUNTERPART, BOLT])
        .actions(&[
            // Another effect creates the token.
            ME.casts(COUNTERPART),
            Resolve,
            ME.controls(BEARS, 2),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 1),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    DUALS
        .titled("Dual Nature's tokens are exiled with it, and no others")
        .interaction(&[COUNTERPART, NATURALIZE])
        .battlefield(
            P0,
            &[DUAL, ISLAND, ISLAND, ISLAND, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[BEARS, COUNTERPART, NATURALIZE])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.controls(BEARS, 2),
            ME.casts(COUNTERPART),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 3),
            ME.casts(NATURALIZE),
            Resolve,
            Resolve,
            ME.controls(BEARS, 2),
        ]),
    DUALS
        .titled("Each Dual Nature exiles its own tokens alone")
        .interaction(&[NATURALIZE])
        .battlefield(P0, &[DUAL, DUAL, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[BEARS, NATURALIZE])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(BEARS, 3),
            ME.casts(NATURALIZE),
            ME.targets(DUAL),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, DUAL, 1),
            ME.controls(BEARS, 2),
        ]),
    DUALS
        .titled("A token created after Dual Nature left stays")
        .interaction(&[NATURALIZE])
        .battlefield(P0, &[DUAL, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[BEARS, NATURALIZE])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            // The trigger that will create the token waits.
            ME.casts(NATURALIZE),
            Resolve,
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, DUAL, 1),
            ME.controls(BEARS, 2),
        ]),
    DUALS
        .titled("Dual Nature exiles a token that another player gained control of")
        .interaction(&[STEAL, NATURALIZE])
        .battlefield(P0, &[DUAL, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[BEARS, NATURALIZE])
        .battlefield(P1, &[MOUNTAIN; 8])
        .hand(P1, &[STEAL])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            advance_to(2, MAIN),
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(BEARS, 2),
            THEM.passes(),
            ME.casts(NATURALIZE),
            Resolve,
            // Nobody can answer the trigger, so it resolves.
            ME.has(Zone::Graveyard, DUAL, 1),
            THEM.controls(BEARS, 1),
        ]),
    DUALS
        .titled("Dual Nature names a creature as it last was on the battlefield")
        .interaction(&[CLONE, RITES])
        .battlefield(
            P0,
            &[
                DUAL, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[CLONE, RITES])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(2, MAIN),
            THEM.casts(BEARS),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 2),
            advance_to(3, MAIN),
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(BEARS),
            // While its token waits to be created, the Clone, which is a Bears, is sacrificed. The
            // card in the graveyard has another name.
            ME.casts(RITES),
            Resolve,
            ME.has(Zone::Graveyard, CLONE, 1),
            // P1's token goes, and then the Clone's token is created.
            Resolve,
            THEM.controls(BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    DUALS
        .titled("Dual Nature keeps a token of the name a renamed creature had lost")
        .interaction(&[WITNESS, COUNTERPART, NAUSEA])
        .battlefield(
            P0,
            &[DUAL, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP],
        )
        .hand(P0, &[WITNESS, COUNTERPART, NAUSEA])
        .actions(&[
            ME.casts(WITNESS),
            Resolve,
            // The token copies the printed name: the name an effect set is not copied.
            ME.casts(COUNTERPART),
            Resolve,
            // Only the 1/1 Legitimate Businessperson dies.
            ME.casts(NAUSEA),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// Fading is an ability, and a permanent whose last fade counter is gone still has it.
pub const FADING: &[Scenario] =
    &[
        Scenario::new("Parallax Inhibitor reads fading and not fade counters")
            .interaction(&[WAVE])
            .permanents(
                P0,
                &[
                    Permanent::new(INHIBITOR),
                    Permanent::new(WAVE),
                    Permanent::new(BEARS).counters(CounterKind::Fade, 1),
                    Permanent::new(PLAINS),
                ],
            )
            .permanents(P1, &[Permanent::new(WAVE).counters(CounterKind::Fade, 2)])
            .actions(&[
                ME.activates(INHIBITOR, 0),
                Resolve,
                ME.has(Zone::Graveyard, INHIBITOR, 1),
                ME.counters(WAVE, CounterKind::Fade, 1),
                ME.counters(BEARS, CounterKind::Fade, 1),
                THEM.counters(WAVE, CounterKind::Fade, 2),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MARKET, NAMES),
    (PRAYERS, COUNTS),
    (PRAYERS, COUNTS_IN_A_POD),
    (DUAL, TOKENS),
    (INHIBITOR, FADING),
];
