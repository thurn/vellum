//! A granted attack trigger that names the permanent that granted it, on Sunfire Torch; a
//! return of the cards a sacrifice before it didn't move, on Bringer of the Last Gift; the
//! permanent whose ability was countered, on Tishana's Tidebinder; and a look with two picks
//! that each name a kind of card, on In the Presence of Ages.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const TORCH: &str = names::SUNFIRE_TORCH;
const BRINGER: &str = names::BRINGER_OF_THE_LAST_GIFT;
const TIDEBINDER: &str = names::TISHANAS_TIDEBINDER;
const AGES: &str = names::IN_THE_PRESENCE_OF_AGES;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

/// "Whenever this creature attacks, you may sacrifice Sunfire Torch": the Equipment's
/// controller sacrifices the Equipment that gave the ability (see CR 201.5a), and the
/// creature deals the damage.
const GRANTED_SACRIFICE: &[Scenario] =
    &[
        Scenario::new("a granted attack trigger sacrifices the Equipment that granted it")
            .battlefield(P0, &[TORCH, BEARS, names::MOUNTAIN])
            .actions(&[
                ME.activates(TORCH, 1),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                Resolve,
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(TORCH, 0),
                THEM.life(18),
            ]),
    ];

/// "Then each player returns all creature cards from their graveyard that weren't put there
/// this way": the sacrificed creatures stay, and the cards that were there return to their
/// owners' battlefields.
const NOT_PUT_THERE: &[Scenario] =
    &[
        Scenario::new("the creatures sacrificed stay while those already in graveyards return")
            .hand(P0, &[BRINGER])
            .battlefield(
                P0,
                &[
                    VANILLA,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .battlefield(P1, &[BEARS])
            .graveyard(P0, &[FLIER])
            .graveyard(P1, &[VANILLA])
            .actions(&[
                ME.casts(BRINGER),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, VANILLA, 1),
                ME.controls(FLIER, 1),
                THEM.controls(VANILLA, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// "That permanent loses all abilities for as long as this creature remains on the
/// battlefield."
const COUNTERED_SOURCE: &[Scenario] = &[Scenario::new(
    "a creature whose ability is countered loses its abilities while the counterer stays",
)
.interaction(&[SORCERER])
.at(2, P1, TurnStep::PrecombatMain)
.hand(P0, &[TIDEBINDER])
.battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
.battlefield(P1, &[SORCERER])
.library(P1, &[names::ISLAND, names::ISLAND])
.actions(&[
    THEM.activates(SORCERER, 0),
    THEM.targets_player(ME),
    ME.casts(TIDEBINDER),
    Resolve,
    ME.target_count(1),
    Resolve,
    ME.life(20),
    THEM.can_activate(SORCERER, false),
])];

/// "You may put a creature card and/or a land card from among them into your hand. Put the
/// rest into your graveyard."
const CREATURE_AND_OR_LAND: &[Scenario] = &[Scenario::new(
    "a revealed creature card and a land card go to the hand and the rest to the graveyard",
)
.hand(P0, &[AGES])
.battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST])
.library(P0, &[VANILLA, names::MOUNTAIN, BEARS, names::PLAINS])
.actions(&[
    ME.casts(AGES),
    Resolve,
    ME.yes(),
    ME.picks(VANILLA),
    ME.yes(),
    ME.picks(names::MOUNTAIN),
    ME.has(Zone::Hand, VANILLA, 1),
    ME.has(Zone::Hand, names::MOUNTAIN, 1),
    ME.has(Zone::Graveyard, BEARS, 1),
    ME.has(Zone::Graveyard, names::PLAINS, 1),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TORCH, GRANTED_SACRIFICE),
    (BRINGER, NOT_PUT_THERE),
    (TIDEBINDER, COUNTERED_SOURCE),
    (AGES, CREATURE_AND_OR_LAND),
];
