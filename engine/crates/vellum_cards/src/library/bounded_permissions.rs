//! Permissions to play cards that stop at a zone, an owner, a kind of card or a point of a later
//! turn, casts that ask for more mana than the spell's own costs, and a choice between payments of
//! mana ([`vellum_card::Duration::ThroughNextCombat`], [`vellum_card::CastTerms::with_surcharge`],
//! [`vellum_card::Governed::PlayOwnedExiledWithThis`], [`vellum_card::Cost::mana_choice`]).
//!
//! [CR 500.5a](https://yawgatog.com/resources/magic-rules/#R5005a): "Effects that last “until end
//! of combat” expire at the end of the combat phase, not at the beginning of the end of combat
//! step."
//! [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the mana
//! cost or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
//! increases, and minus all cost reductions."

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const CANNONADE: &str = names::BRAZEN_CANNONADE;
const IGNITE: &str = names::IGNITE_THE_FUTURE;
const ISU: &str = names::ISU_THE_ABOMINABLE;
const BOX: &str = names::KAYLAS_MUSIC_BOX;
const OGRE: &str = names::OGRE_BATTLECASTER;
const SANWELL: &str = names::SANWELL_AVENGER_ACE;
const SCOURGE: &str = names::SCOURGE_OF_NEL_TOTH;
const SILAS: &str = names::SILAS_RENN_SEEKER_ADEPT;
const ZASK: &str = names::ZASK_SKITTERING_SWARMLORD;

const BEARS: &str = names::GRIZZLY_BEARS;
const COCKROACH: &str = names::GIANT_COCKROACH;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const CRYPT: &str = names::TORMODS_CRYPT;
const DIGNITARY: &str = names::STONEHORN_DIGNITARY;
const DISENCHANT: &str = names::DISENCHANT;
const DIVINATION: &str = names::DIVINATION;
const DRAGON: &str = names::SHIVAN_DRAGON;
const ELECTROMANCER: &str = names::GOBLIN_ELECTROMANCER;
const FULL_THROTTLE: &str = names::FULL_THROTTLE;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const SHOCK: &str = names::SHOCK;
const STEAL_ARTIFACT: &str = names::STEAL_ARTIFACT;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const SNOW_FOREST: &str = names::SNOW_COVERED_FOREST;
const SNOW_MOUNTAIN: &str = names::SNOW_COVERED_MOUNTAIN;

/// Player 0 has attacked, and exiled Shock as their second main phase began.
const RAIDED: Scenario = Scenario::setup()
    .battlefield(P0, &[CANNONADE, BEARS, MOUNTAIN])
    .library(P0, &[SHOCK, ISLAND, ISLAND, ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND]);

pub const CANNONADE_SCENARIOS: &[Scenario] = &[
    RAIDED
        .titled("a card exiled by raid can be cast during combat of your next turn")
        .interaction(&[SHOCK])
        .actions(&[
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            ME.has(Zone::Exile, SHOCK, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    // Passing and playing the land drawn are all that is left in the second main phase.
    RAIDED
        .titled("a card exiled by raid can't be cast after combat of your next turn")
        .interaction(&[SHOCK])
        .actions(&[
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            ME.deciding(DecisionKind::Priority, 2),
            ME.has(Zone::Exile, SHOCK, 1),
        ]),
    // No combat phase of that turn ends, so the permission lasts through the turn, and no longer.
    RAIDED
        .titled("a card exiled by raid can be cast all turn if your next combat is skipped")
        .interaction(&[SHOCK, DIGNITARY])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[DIGNITARY])
        .actions(&[
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(DIGNITARY),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PostcombatMain),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    RAIDED
        .titled("a card exiled by raid can't be cast on the turn after a skipped combat")
        .interaction(&[SHOCK, DIGNITARY])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[DIGNITARY])
        .actions(&[
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(DIGNITARY),
            Resolve,
            Resolve,
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // Later combat phases of the turn the card was exiled on are not those of the next turn.
    RAIDED
        .titled("an extra combat phase this turn doesn't end raid's permission")
        .interaction(&[SHOCK, FULL_THROTTLE])
        .battlefield(
            P0,
            &[
                CANNONADE, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[FULL_THROTTLE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            ME.casts(FULL_THROTTLE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
];

pub const IGNITE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Ignite the Future cast from a graveyard lets a dragon be cast for nothing")
        .interaction(&[DRAGON])
        .battlefield(P0, &[MOUNTAIN; 8])
        .graveyard(P0, &[IGNITE])
        .library(P0, &[DRAGON, ISLAND, BEARS, ISLAND, ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: IGNITE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.has(Zone::Exile, IGNITE, 1),
            Action::Cast {
                player: P0,
                card: DRAGON,
                face: FaceIx::FRONT,
                costs: Castings::FREE,
            },
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    // Four Mountains paid for Ignite the Future, and nothing is left for the Shock.
    Scenario::new("Ignite the Future cast from a hand asks for each spell's cost")
        .interaction(&[SHOCK, DRAGON])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[IGNITE])
        .library(P0, &[SHOCK, DRAGON, SHOCK, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(IGNITE),
            Resolve,
            ME.deciding(DecisionKind::Priority, 1),
            advance_to(3, TurnStep::PostcombatMain),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

pub const ISU_SCENARIOS: &[Scenario] = &[
    // The Forest and the snow land pay {G}, the Plains {W}, and nothing pays {U}.
    Scenario::new("Isu offers each color that can be paid once, and declining")
        .battlefield(P0, &[ISU, FOREST, PLAINS])
        .library(P0, &[SNOW_FOREST, ISLAND])
        .actions(&[
            ME.plays(SNOW_FOREST),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            ME.chooses_number(1),
            ME.tapped(PLAINS, 1),
            ME.counters(ISU, CounterKind::PlusOne, 1),
            ME.pt(ISU, 6, 6),
        ]),
    Scenario::new("Isu asks nothing of a player who can pay none of the three colors")
        .battlefield(P0, &[ISU])
        .library(P0, &[SNOW_MOUNTAIN, ISLAND])
        .actions(&[
            ME.plays(SNOW_MOUNTAIN),
            Resolve,
            ME.deciding(DecisionKind::Priority, 1),
            ME.counters(ISU, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Isu lets no land that isn't snow be played from a library")
        .battlefield(P0, &[ISU])
        .library(P0, &[ISLAND, ISLAND])
        .hand(P0, &[FOREST])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

pub const BOX_SCENARIOS: &[Scenario] = &[
    Scenario::new("cards exiled with Kayla's Music Box are played for their own costs")
        .permanents(
            P0,
            &[
                Permanent::new(BOX).exiled_with(&[FOREST, BEARS]),
                Permanent::new(FOREST),
            ],
        )
        .actions(&[
            ME.activates(BOX, 1),
            Resolve,
            ME.plays(FOREST),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(FOREST, 2),
        ]),
    Scenario::new("Kayla's Music Box's permission lasts though the box is destroyed")
        .interaction(&[DISENCHANT])
        .permanents(
            P0,
            &[
                Permanent::new(BOX).exiled_with(&[BEARS]),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .hand(P0, &[DISENCHANT])
        .actions(&[
            ME.activates(BOX, 1),
            Resolve,
            ME.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, BOX, 1),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // The thief owns no card exiled with the box, so only passing is left.
    Scenario::new("a stolen Kayla's Music Box plays none of its owner's cards")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[STEAL_ARTIFACT])
        .permanents(P0, &[Permanent::new(BOX).exiled_with(&[ORNITHOPTER])])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[STEAL_ARTIFACT])
        .actions(&[
            THEM.casts(STEAL_ARTIFACT),
            Resolve,
            THEM.controls(BOX, 1),
            THEM.activates(BOX, 1),
            Resolve,
            THEM.deciding(DecisionKind::Priority, 1),
            ME.has(Zone::Exile, ORNITHOPTER, 1),
        ]),
];

pub const OGRE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Ogre Battlecaster's spell costs {R}{R} more and is exiled")
        .interaction(&[SHOCK])
        .battlefield(P0, &[OGRE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[SHOCK])
        .actions(&[
            ME.attacks_with(OGRE),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.pt(OGRE, 4, 3),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, SHOCK, 1),
        ]),
    Scenario::new("Ogre Battlecaster offers no spell whose whole cost can't be paid")
        .interaction(&[SHOCK])
        .battlefield(P0, &[OGRE, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[SHOCK])
        .actions(&[
            ME.attacks_with(OGRE),
            Resolve,
            ME.deciding(DecisionKind::Priority, 1),
            ME.has(Zone::Graveyard, SHOCK, 1),
            ME.pt(OGRE, 3, 3),
        ]),
    // Divination costs {2}{U}. The Electromancer takes {1} off, and {R}{R} stays.
    Scenario::new("a reduction takes no colored mana off Ogre Battlecaster's added cost")
        .interaction(&[DIVINATION, ELECTROMANCER])
        .battlefield(
            P0,
            &[OGRE, ELECTROMANCER, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN],
        )
        .graveyard(P0, &[DIVINATION])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.attacks_with(OGRE),
            ME.done_attacking(),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            ME.tapped(ISLAND, 2),
            ME.tapped(MOUNTAIN, 2),
            Resolve,
            ME.pt(OGRE, 6, 3),
        ]),
    Scenario::new("Ogre Battlecaster gets the mana value of a spell that was countered")
        .interaction(&[SHOCK])
        .battlefield(P0, &[OGRE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[SHOCK])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.attacks_with(OGRE),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Exile, SHOCK, 1),
            ME.pt(OGRE, 4, 3),
            THEM.life(20),
        ]),
];

pub const SANWELL_SCENARIOS: &[Scenario] = &[
    Scenario::new("Sanwell casts one artifact creature and buries the rest")
        .battlefield(P0, &[SANWELL])
        .library(
            P0,
            &[
                ORNITHOPTER,
                SCIMITAR,
                ORNITHOPTER,
                ISLAND,
                ISLAND,
                ISLAND,
                SWAMP,
            ],
        )
        .actions(&[
            ME.attacks_with(SANWELL),
            Resolve,
            // Declining, or either Ornithopter: Leonin Scimitar is no creature.
            ME.chooses(DecisionKind::CastOffer, ORNITHOPTER),
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 6),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
        ]),
    Scenario::new("Sanwell is dealt no damage while your artifact creature attacks")
        .interaction(&[SHOCK])
        .battlefield(P0, &[SANWELL, ORNITHOPTER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SHOCK, SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(ORNITHOPTER),
            ME.done_attacking(),
            THEM.casts(SHOCK),
            THEM.targets(SANWELL),
            Resolve,
            ME.controls(SANWELL, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(SANWELL),
            ME.controls(SANWELL, 0),
        ]),
];

pub const SCOURGE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Scourge of Nel Toth can't be cast from a graveyard for one creature")
            .battlefield(P0, &[BEARS, SWAMP, SWAMP])
            .graveyard(P0, &[SCOURGE])
            .hand(P0, &[ISLAND])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];

pub const SILAS_SCENARIOS: &[Scenario] = &[
    // Passing, and playing the land drawn: the permission ended with the turn it was given.
    Scenario::new("Silas Renn's artifact can't be cast on a later turn")
        .battlefield(P0, &[SILAS])
        .graveyard(P0, &[ORNITHOPTER])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(SILAS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Priority, 2),
            ME.has(Zone::Graveyard, ORNITHOPTER, 1),
        ]),
];

pub const ZASK_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Zask mills two cards though the dead Insect has left the graveyard")
            .interaction(&[COCKROACH, CRYPT, SHOCK])
            .battlefield(P0, &[ZASK, COCKROACH])
            .library(P0, &[SWAMP, FOREST, ISLAND])
            .battlefield(P1, &[CRYPT, MOUNTAIN])
            .hand(P1, &[SHOCK])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets(COCKROACH),
                Resolve,
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.has(Zone::Exile, COCKROACH, 1),
                Resolve,
                ME.has(Zone::Graveyard, SWAMP, 1),
                ME.has(Zone::Graveyard, FOREST, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (CANNONADE, CANNONADE_SCENARIOS),
    (IGNITE, IGNITE_SCENARIOS),
    (ISU, ISU_SCENARIOS),
    (BOX, BOX_SCENARIOS),
    (OGRE, OGRE_SCENARIOS),
    (SANWELL, SANWELL_SCENARIOS),
    (SCOURGE, SCOURGE_SCENARIOS),
    (SILAS, SILAS_SCENARIOS),
    (ZASK, ZASK_SCENARIOS),
];
