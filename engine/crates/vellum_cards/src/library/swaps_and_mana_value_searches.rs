//! Scenarios for aura swap ([CR 702.65a]), fortify ([CR 702.67a]), transfigure ([CR 702.71a]) and
//! transmute ([CR 702.53a]).
//!
//! [CR 702.53a]: https://yawgatog.com/resources/magic-rules/#R70253a
//! [CR 702.65a]: https://yawgatog.com/resources/magic-rules/#R70265a
//! [CR 702.67a]: https://yawgatog.com/resources/magic-rules/#R70267a
//! [CR 702.71a]: https://yawgatog.com/resources/magic-rules/#R70271a

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const WINGS: &str = names::ARCANUM_WINGS;
const GARRISON: &str = names::DARKSTEEL_GARRISON;
const WRITHER: &str = names::FLESHWRITHER;
const WEST: &str = names::TOLARIA_WEST;
const DRIFT: &str = names::DRIFT_OF_PHANTASMS;
const STRENGTH: &str = names::HOLY_STRENGTH;
const GROWTH: &str = names::WILD_GROWTH;
const BEARS: &str = props::GREEN_CREATURE.card;

/// Two lands to cast Arcanum Wings and three to swap it.
const FIVE_ISLANDS: &[&str] = &[
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    BEARS,
];

/// "Exchange this Aura with an Aura card in your hand."
const SWAPS: &[Scenario] = &[
    Scenario::new("Arcanum Wings trades places with an Aura card that enchants the same creature")
        .interaction(&[STRENGTH])
        .battlefield(P0, FIVE_ISLANDS)
        .hand(P0, &[WINGS, STRENGTH])
        .actions(&[
            ME.casts(WINGS),
            Resolve,
            ME.activates(WINGS, 2),
            Resolve,
            ME.picks_up_to(STRENGTH),
            ME.controls(STRENGTH, 1),
            ME.controls(WINGS, 0),
            ME.has(Zone::Hand, WINGS, 1),
            ME.has(Zone::Hand, STRENGTH, 0),
            ME.pt(BEARS, 3, 4),
        ]),
    Scenario::new("Arcanum Wings may stay where it is")
        .interaction(&[STRENGTH])
        .battlefield(P0, FIVE_ISLANDS)
        .hand(P0, &[WINGS, STRENGTH])
        .actions(&[
            ME.casts(WINGS),
            Resolve,
            ME.activates(WINGS, 2),
            Resolve,
            ME.done_picking(),
            ME.controls(WINGS, 1),
            ME.has(Zone::Hand, STRENGTH, 1),
        ]),
    // Ruling: "If on resolution, half the exchange can’t be completed (such as if the only Aura in
    // your hand can’t enchant the permanent), nothing happens."
    Scenario::new(
        "Arcanum Wings on a creature can't be exchanged for an Aura that enchants a land",
    )
    .interaction(&[GROWTH])
    .battlefield(P0, FIVE_ISLANDS)
    .hand(P0, &[WINGS, GROWTH])
    .actions(&[
        ME.casts(WINGS),
        Resolve,
        ME.activates(WINGS, 2),
        Resolve,
        ME.controls(WINGS, 1),
        ME.has(Zone::Hand, GROWTH, 1),
    ]),
    // The Aura that left is not exchanged, and nobody is asked for a card.
    Scenario::new("Arcanum Wings that left in response to its ability is exchanged for nothing")
        .interaction(&[STRENGTH, names::UNSUMMON])
        .battlefield(P0, FIVE_ISLANDS)
        .hand(P0, &[WINGS, STRENGTH])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::UNSUMMON])
        .actions(&[
            ME.casts(WINGS),
            Resolve,
            ME.activates(WINGS, 2),
            THEM.casts(names::UNSUMMON),
            // Nobody can respond once Unsummon has resolved, so the ability resolves too.
            Resolve,
            ME.has(Zone::Graveyard, WINGS, 1),
            ME.has(Zone::Hand, STRENGTH, 1),
        ]),
];

/// "Fortify {3}", and what Darksteel Garrison gives the land.
const FORTIFIED: &[Scenario] = &[
    // Ruling: "The second ability triggers whenever the fortified land becomes tapped, not just when
    // it’s tapped for mana."
    Scenario::new("Darksteel Garrison triggers as Icy Manipulator taps its land")
        .interaction(&[names::ICY_MANIPULATOR, names::EVOLVING_WILDS])
        .battlefield(
            P0,
            &[
                GARRISON,
                BEARS,
                names::ICY_MANIPULATOR,
                // It makes no mana, so it pays for neither ability.
                names::EVOLVING_WILDS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(GARRISON, 2),
            ME.targets(names::EVOLVING_WILDS),
            Resolve,
            ME.activates(names::ICY_MANIPULATOR, 0),
            ME.targets(names::EVOLVING_WILDS),
            Resolve,
            ME.tapped(names::EVOLVING_WILDS, 1),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("Darksteel Garrison's land survives Stone Rain")
        .interaction(&[names::STONE_RAIN])
        .battlefield(
            P0,
            &[
                GARRISON,
                names::FOREST,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::STONE_RAIN])
        .actions(&[
            ME.activates(GARRISON, 2),
            ME.targets(names::FOREST),
            Resolve,
            ME.casts(names::STONE_RAIN),
            ME.targets(names::FOREST),
            Resolve,
            ME.controls(names::FOREST, 1),
            ME.has(Zone::Graveyard, names::STONE_RAIN, 1),
        ]),
    Scenario::new("Darksteel Garrison stays on the battlefield as its land leaves")
        .interaction(&[names::BOOMERANG])
        .battlefield(
            P0,
            &[
                GARRISON,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::BOOMERANG])
        .actions(&[
            ME.activates(GARRISON, 2),
            ME.targets(names::FOREST),
            Resolve,
            ME.casts(names::BOOMERANG),
            ME.targets(names::FOREST),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.controls(GARRISON, 1),
        ]),
];

/// "Search your library for a creature card with the same mana value as this creature": 4. Neither
/// the creature card of mana value 2 nor the sorcery card of mana value 4 is found.
const TRANSFIGURED: &[Scenario] = &[
    Scenario::new("Fleshwrither becomes a creature card of its own mana value")
        .interaction(&[names::WRATH_OF_GOD])
        .battlefield(P0, &[WRITHER, names::SWAMP, names::SWAMP, names::SWAMP])
        .library(P0, &[BEARS, names::WRATH_OF_GOD, WRITHER])
        .actions(&[
            ME.activates(WRITHER, 0),
            ME.has(Zone::Graveyard, WRITHER, 1),
            Resolve,
            ME.picks_up_to(WRITHER),
            ME.controls(WRITHER, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Fleshwrither finds no card of another mana value or type")
        .interaction(&[names::WRATH_OF_GOD])
        .battlefield(P0, &[WRITHER, names::SWAMP, names::SWAMP, names::SWAMP])
        .library(P0, &[BEARS, names::WRATH_OF_GOD])
        .actions(&[
            ME.activates(WRITHER, 0),
            Resolve,
            ME.has(Zone::Graveyard, WRITHER, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
];

/// "Search your library for a card with the same mana value as this card": a land card's is 0.
const LAND_TRANSMUTED: &[Scenario] =
    &[
        Scenario::new("Tolaria West is transmuted into a card of mana value 0")
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .hand(P0, &[WEST])
            .library(P0, &[BEARS, names::ORNITHOPTER, names::ISLAND])
            .actions(&[
                ME.activates(WEST, 2),
                ME.has(Zone::Graveyard, WEST, 1),
                Resolve,
                ME.picks_up_to(names::ORNITHOPTER),
                ME.has(Zone::Hand, names::ORNITHOPTER, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];

/// The discarded card's mana value is 3, read as it was in the hand.
const CREATURE_TRANSMUTED: &[Scenario] =
    &[
        Scenario::new("Drift of Phantasms is transmuted into a card of mana value 3")
            .interaction(&[names::STONE_RAIN])
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .hand(P0, &[DRIFT])
            .library(P0, &[BEARS, names::STONE_RAIN, names::ISLAND])
            .actions(&[
                ME.activates(DRIFT, 0),
                Resolve,
                ME.picks_up_to(names::STONE_RAIN),
                ME.has(Zone::Hand, names::STONE_RAIN, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WINGS, SWAPS),
    (GARRISON, FORTIFIED),
    (WRITHER, TRANSFIGURED),
    (WEST, LAND_TRANSMUTED),
    (DRIFT, CREATURE_TRANSMUTED),
];
