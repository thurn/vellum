//! "Whenever you exert a creature" ([CR 701.43a]), a search of two zones for one card of each
//! name, a search for cards with different names that reveals them ([CR 201.2b]), a search for up
//! to zero cards, damage a
//! resolved ability sends to the enchanted creature instead ([CR 614.9]), and eternalize with a
//! card to discard ([CR 702.129a]).
//!
//! [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//! [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
//! [CR 702.129a]: https://yawgatog.com/resources/magic-rules/#R702129a

use vellum_card::{Castings, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SURVIVORS: &str = names::RESOLUTE_SURVIVORS;
const VIZIER: &str = names::VIZIER_OF_THE_TRUE;
const PAINCASTER: &str = names::FERVENT_PAINCASTER;
const ENCOURAGEMENT: &str = names::NISSAS_ENCOURAGEMENT;
const BEHEMOTH: &str = names::BRAMBLEWEFT_BEHEMOTH;
const NISSA: &str = names::NISSA_GENESIS_MAGE;
const MENAGERIE: &str = names::UNCAGE_THE_MENAGERIE;
const GRACE: &str = names::SAVING_GRACE;
const DISENCHANT: &str = names::DISENCHANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const CHAMPION: &str = names::SUNSCOURGE_CHAMPION;
const ARCHIVIST: &str = names::ARCHIVIST_OF_OGHMA;
const TRICKSTER: &str = names::COSIS_TRICKSTER;
const TRAVERSE: &str = names::TRAVERSE_THE_OUTLANDS;
const RITES: &str = names::RITES_OF_SPRING;
const SCAPESHIFT: &str = names::SCAPESHIFT;
const SETTLE: &str = names::SETTLE_THE_WRECKAGE;
const WURM: &str = names::PANGLACIAL_WURM;
const SPHERE: &str = names::SHIELD_SPHERE;
const BEARS: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

const EXERTED: &[Scenario] = &[
    Scenario::new("Exerting an attacker is seen by an ability that watches exertion")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SURVIVORS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SURVIVORS),
            ME.yes(),
            stack(1),
            Resolve,
            THEM.life(19),
            ME.life(21),
            ME.tapped(SURVIVORS, 1),
        ]),
    Scenario::new("A creature exerted as a cost is exerted too")
        .interaction(&[PAINCASTER])
        .battlefield(P0, &[SURVIVORS, PAINCASTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(PAINCASTER, 1),
            ME.targets(BEARS),
            stack(2),
            Resolve,
            THEM.life(19),
            ME.life(21),
            Resolve,
        ]),
];

const TAPPED: &[Scenario] =
    &[
        Scenario::new("Exerting another creature taps an opponent's creature")
            .interaction(&[PAINCASTER])
            .battlefield(P0, &[VIZIER, PAINCASTER])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(PAINCASTER, 1),
                ME.targets(BEARS),
                stack(2),
                Resolve,
                THEM.tapped(BEARS, 1),
            ]),
    ];

const FOUND: &[Scenario] =
    &[
        Scenario::new("One card of each name is found in the library and the graveyard")
            .interaction(&[BEHEMOTH, NISSA])
            .battlefield(P0, &[FOREST; 5])
            .hand(P0, &[ENCOURAGEMENT])
            .library(P0, &[NISSA, PLAINS, FOREST])
            .graveyard(P0, &[BEHEMOTH])
            .actions(&[
                ME.casts(ENCOURAGEMENT),
                Resolve,
                // The library's two first, which XMage asks for before the graveyard's.
                // The graveyard's Behemoth must be found, so no pick can end the search
                // before it, and the last card is the only one left.
                ME.picks(FOREST),
                ME.picks(NISSA),
                ME.has(Zone::Hand, FOREST, 1),
                ME.has(Zone::Hand, BEHEMOTH, 1),
                ME.has(Zone::Hand, NISSA, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];

const DIFFERENT: &[Scenario] = &[
    Scenario::new("Only one card of each name with that mana value is found")
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[MENAGERIE])
        .library(P0, &[BEARS, BEARS, PLAINS])
        .actions(&[
            ME.casts(MENAGERIE),
            ME.x(2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Library, BEARS, 1),
        ]),
    // The ruling: with X as 0 the library is searched, and shuffled, for nothing.
    Scenario::new("With X as 0 the library is still searched")
        .interaction(&[ARCHIVIST])
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[MENAGERIE])
        .library(P0, &[BEARS, PLAINS])
        .battlefield(P1, &[ARCHIVIST])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(MENAGERIE),
            Resolve,
            Resolve,
            THEM.life(21),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("With X as 0 a creature card with mana value 0 stays in the library")
        .interaction(&[ARCHIVIST, SPHERE])
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[MENAGERIE])
        .library(P0, &[SPHERE, PLAINS])
        .battlefield(P1, &[ARCHIVIST])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(MENAGERIE),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(21),
            ME.has(Zone::Library, SPHERE, 1),
        ]),
];

/// P0 has `card` in hand with `lands`, and P1's `watcher` sees P0 search or shuffle.
const fn watched(
    name: &'static str,
    card: &'static [&'static str],
    lands: &'static [&'static str],
    watcher: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .interaction(watcher)
        .battlefield(P0, lands)
        .hand(P0, card)
        .library(P0, &[FOREST, PLAINS])
        .battlefield(P1, watcher)
        .library(P1, &[PLAINS, PLAINS])
}

// X is the greatest power among creatures P0 controls, who has none.
const NO_POWER: &[Scenario] = &[
    watched(
        "With no creatures the library is still searched",
        &[TRAVERSE],
        &[FOREST; 5],
        &[ARCHIVIST],
    )
    .actions(&[
        ME.casts(TRAVERSE),
        Resolve,
        stack(1),
        Resolve,
        THEM.life(21),
        ME.has_cards(Zone::Library, 2),
    ]),
    watched(
        "With no creatures the library is still shuffled",
        &[TRAVERSE],
        &[FOREST; 5],
        &[TRICKSTER],
    )
    .actions(&[
        ME.casts(TRAVERSE),
        Resolve,
        stack(1),
        ME.has_cards(Zone::Library, 2),
    ]),
    Scenario::new("Panglacial Wurm is cast during a search for up to 0 cards")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST; 12])
        .hand(P0, &[TRAVERSE])
        .library(P0, &[WURM, FOREST, PLAINS])
        .actions(&[
            ME.casts(TRAVERSE),
            Resolve,
            // The Wurm or nothing: no land may be found.
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.answers(
                DecisionKind::ChooseUpTo,
                Pick::Cast {
                    card: WURM,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                },
            ),
            ME.has_cards(Zone::Library, 2),
            Resolve,
            ME.controls(WURM, 1),
        ]),
];

const NONE_DISCARDED: &[Scenario] = &[watched(
    "With nothing discarded the library is still searched",
    &[RITES, BEARS],
    &[FOREST; 2],
    &[ARCHIVIST],
)
.actions(&[
    ME.casts(RITES),
    Resolve,
    ME.done_picking(),
    stack(1),
    Resolve,
    THEM.life(21),
    ME.has_cards(Zone::Library, 2),
])];

const NONE_SACRIFICED: &[Scenario] = &[watched(
    "With nothing sacrificed the library is still searched",
    &[SCAPESHIFT],
    &[FOREST; 4],
    &[ARCHIVIST],
)
.actions(&[
    ME.casts(SCAPESHIFT),
    Resolve,
    ME.done_picking(),
    stack(1),
    Resolve,
    THEM.life(21),
    ME.has_cards(Zone::Library, 2),
])];

const NONE_EXILED: &[Scenario] = &[watched(
    "With nothing exiled the target player may still search",
    &[SETTLE],
    &[PLAINS; 4],
    &[ARCHIVIST],
)
.actions(&[
    ME.casts(SETTLE),
    ME.targets_player(ME),
    Resolve,
    ME.yes(),
    stack(1),
    Resolve,
    THEM.life(21),
    ME.has_cards(Zone::Library, 2),
])];

const REDIRECTED: &[Scenario] = &[
    Scenario::new("Damage to you is dealt to the enchanted creature for the turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[GRACE, BOLT])
        .actions(&[
            ME.casts(GRACE),
            Resolve,
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Damage still goes to the creature after Saving Grace has left")
        .interaction(&[BOLT, DISENCHANT])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[GRACE, DISENCHANT, BOLT])
        .actions(&[
            ME.casts(GRACE),
            Resolve,
            Resolve,
            ME.casts(DISENCHANT),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const ETERNALIZED: &[Scenario] =
    &[
        Scenario::new("Eternalize discards a card and makes a 4/4 copy")
            .battlefield(P0, &[PLAINS; 4])
            .graveyard(P0, &[CHAMPION])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.activates(CHAMPION, 1),
                ME.has(Zone::Exile, CHAMPION, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                Resolve,
                ME.controls(CHAMPION, 1),
                Resolve,
                ME.life(24),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SURVIVORS, EXERTED),
    (VIZIER, TAPPED),
    (ENCOURAGEMENT, FOUND),
    (MENAGERIE, DIFFERENT),
    (TRAVERSE, NO_POWER),
    (RITES, NONE_DISCARDED),
    (SCAPESHIFT, NONE_SACRIFICED),
    (SETTLE, NONE_EXILED),
    (GRACE, REDIRECTED),
    (CHAMPION, ETERNALIZED),
];
