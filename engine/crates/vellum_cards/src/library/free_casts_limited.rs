//! Casts from an effect that are limited by zone, mana or Equipment: an artifact cast from a hand or
//! graveyard for life, a card of a random opponent's library played until end of turn whose owner
//! loses life as it is cast, a creature that is exiled unless mana was spent on it, and a free cast
//! limited by the Equipment attached to an attacker.

use vellum_card::{Castings, FaceIx, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ANRAKYR: &str = names::ANRAKYR_THE_TRAVELLER;
const POWERS: &str = names::THE_RUINOUS_POWERS;
const SPAWN: &str = names::PRIMEVAL_SPAWN;
const TETSUO: &str = names::TETSUO_IMPERIAL_CHAMPION;
const SOL_RING: &str = names::SOL_RING;
const JUGGERNAUT: &str = names::JUGGERNAUT;
const OMNISCIENCE: &str = names::OMNISCIENCE;
const CLONE: &str = names::CLONE;
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const HUMILITY: &str = names::HUMILITY;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BONESPLITTER: &str = names::BONESPLITTER;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

const ATTACKING: Scenario = Scenario::setup()
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4]);

const FOR_LIFE: &[Scenario] = &[
    ATTACKING
        .titled("Anrakyr casts an artifact from a graveyard for its mana value in life")
        .interaction(&[SOL_RING])
        .battlefield(P0, &[ANRAKYR])
        .graveyard(P0, &[SOL_RING])
        .actions(&[
            ME.attacks_with(ANRAKYR),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SOL_RING),
            ME.life(19),
            Resolve,
            ME.controls(SOL_RING, 1),
        ]),
    ATTACKING
        .titled("Anrakyr casts an artifact from a hand for its mana value in life")
        .interaction(&[JUGGERNAUT])
        .battlefield(P0, &[ANRAKYR])
        .hand(P0, &[JUGGERNAUT])
        .actions(&[
            ME.attacks_with(ANRAKYR),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, JUGGERNAUT),
            ME.life(16),
            Resolve,
            ME.controls(JUGGERNAUT, 1),
        ]),
    ATTACKING
        .titled("Anrakyr offers no artifact whose mana value is more than the life left")
        .interaction(&[JUGGERNAUT])
        .life(P0, 3)
        .battlefield(P0, &[ANRAKYR])
        .hand(P0, &[JUGGERNAUT])
        .actions(&[
            ME.attacks_with(ANRAKYR),
            Resolve,
            ME.life(3),
            ME.has(Zone::Hand, JUGGERNAUT, 1),
        ]),
];

const UPKEEP: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::End)
    .library(P0, &[ISLAND; 4])
    .battlefield(P0, &[POWERS, MOUNTAIN, MOUNTAIN, MOUNTAIN]);

const BORROWED: &[Scenario] = &[
    UPKEEP
        .titled("a spell cast from the random opponent's library costs its owner its mana value")
        .library(P1, &[GROUND, FOREST, FOREST])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(GROUND),
            Resolve,
            THEM.life(18),
            Resolve,
            ME.controls(GROUND, 1),
        ]),
    UPKEEP
        .titled("a land played from the random opponent's library costs its owner nothing")
        .library(P1, &[FOREST, FOREST, FOREST])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
            THEM.life(20),
        ]),
];

/// Lands for Primeval Spawn's {5}{W}{U}{B}{R}{G} and then four more mana, white and blue among it.
const PAID: Scenario = ATTACKING.battlefield(
    P0,
    &[
        PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN,
        FOREST, FOREST, FOREST,
    ],
);

/// Casts `card` without paying its mana cost, the only way it is offered with no mana.
const fn free(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

const FREE_SPAWN: Action = free(SPAWN);
const FREE_CLONE: Action = free(CLONE);

const UNPAID: &[Scenario] = &[
    ATTACKING
        .titled("Primeval Spawn cast without mana is exiled instead of entering")
        .interaction(&[OMNISCIENCE])
        .battlefield(P0, &[OMNISCIENCE])
        .hand(P0, &[SPAWN])
        .actions(&[
            FREE_SPAWN,
            Resolve,
            ME.controls(SPAWN, 0),
            ME.has(Zone::Exile, SPAWN, 1),
            ME.has_cards(Zone::Library, 4),
        ]),
    ATTACKING
        .titled("Primeval Spawn with its abilities removed enters though cast without mana")
        .interaction(&[HUMILITY, OMNISCIENCE])
        .battlefield(P0, &[OMNISCIENCE, HUMILITY])
        .hand(P0, &[SPAWN])
        .actions(&[FREE_SPAWN, Resolve, ME.controls(SPAWN, 1)]),
    PAID.titled("a Clone paid with mana enters as a Primeval Spawn")
        .interaction(&[CLONE])
        .hand(P0, &[SPAWN, CLONE])
        .actions(&[
            ME.casts(SPAWN),
            Resolve,
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(SPAWN),
            ME.controls(SPAWN, 2),
        ]),
    Scenario::setup()
        .titled("a Clone cast without mana is exiled instead of entering as a Primeval Spawn")
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .battlefield(
            P0,
            &[
                OMNISCIENCE,
                PLAINS,
                PLAINS,
                ISLAND,
                ISLAND,
                ISLAND,
                SWAMP,
                SWAMP,
                MOUNTAIN,
                FOREST,
                FOREST,
            ],
        )
        .interaction(&[CLONE, OMNISCIENCE])
        .hand(P0, &[SPAWN, CLONE])
        .actions(&[
            ME.casts(SPAWN),
            Resolve,
            FREE_CLONE,
            Resolve,
            ME.picks_up_to(SPAWN),
            ME.controls(SPAWN, 1),
            ME.has(Zone::Exile, CLONE, 1),
        ]),
    PAID.titled("a token copy of Primeval Spawn is exiled instead of entering")
        .interaction(&[COUNTERPART])
        .hand(P0, &[SPAWN, COUNTERPART])
        .actions(&[
            ME.casts(SPAWN),
            Resolve,
            ME.casts(COUNTERPART),
            Resolve,
            ME.controls(SPAWN, 1),
        ]),
    PAID.titled("Primeval Spawn leaving casts spells of total mana value 10 or less")
        .interaction(&[SWORDS])
        .hand(P0, &[SPAWN, SWORDS])
        .library(P0, &[GROUND, FLIER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SPAWN),
            Resolve,
            ME.casts(SWORDS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GROUND),
            ME.chooses(DecisionKind::CastOffer, FLIER),
            Resolve,
            Resolve,
            ME.controls(GROUND, 1),
            ME.controls(FLIER, 1),
        ]),
];

const EQUIPPED: Scenario = ATTACKING
    .battlefield(P0, &[TETSUO, BONESPLITTER, MOUNTAIN, MOUNTAIN])
    .interaction(&[BONESPLITTER]);

const BY_EQUIPMENT: &[Scenario] = &[
    EQUIPPED
        .titled("Tetsuo killed before its ability resolves is not equipped, so nothing is done")
        .interaction(&[BONESPLITTER, BOLT])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            ME.activates(BONESPLITTER, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(TETSUO),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.targets_player(THEM),
            THEM.casts(BOLT),
            THEM.targets(TETSUO),
            Resolve,
            ME.controls(TETSUO, 0),
            THEM.life(20),
        ]),
    EQUIPPED
        .titled("Tetsuo deals damage equal to the greatest mana value of its Equipment")
        .actions(&[
            ME.activates(BONESPLITTER, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TETSUO),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
    EQUIPPED
        .titled("Tetsuo casts a spell no greater in mana value than its Equipment")
        .interaction(&[BONESPLITTER, BOLT])
        .hand(P0, &[BOLT, COUNTERSPELL])
        .actions(&[
            ME.activates(BONESPLITTER, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TETSUO),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    ATTACKING
        .titled("Tetsuo does nothing as it attacks without Equipment")
        .battlefield(P0, &[TETSUO])
        .actions(&[
            ME.attacks_with(TETSUO),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANRAKYR, FOR_LIFE),
    (POWERS, BORROWED),
    (SPAWN, UNPAID),
    (TETSUO, BY_EQUIPMENT),
];
