//! Discover ([CR 701.57](https://yawgatog.com/resources/magic-rules/#R70157)).

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const BEARS: &str = names::GRIZZLY_BEARS;
const CURATOR: &str = names::CURATOR_OF_SUNS_CREATION;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const GIANT: &str = names::HILL_GIANT;
const JUSTICE: &str = names::ZOYOWAS_JUSTICE;
const LIONS: &str = names::SAVANNAH_LIONS;
const MOTHER_LODE: &str = names::HIT_THE_MOTHER_LODE;
const TREASURE: &str = "Treasure Token";
const VORTEX: &str = names::MONSTROUS_VORTEX;

/// P0 casts Colossal Dreadmaw, mana value 6, with Monstrous Vortex and Curator of Sun's Creation.
const fn vortex_and_curator(title: &'static str, library: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .battlefield(
            P0,
            &[
                CURATOR,
                VORTEX,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[DREADMAW])
        .library(P0, library)
}

/// "Whenever you discover, discover again for the same value. This ability triggers only once each
/// turn." It triggers once the whole process is done ([CR 701.57b]): "A player has “discovered”
/// after the process described in 701.57a is complete, even if some or all of those actions were
/// impossible."
///
/// [CR 701.57b]: https://yawgatog.com/resources/magic-rules/#R70157b
const AGAIN: &[Scenario] = &[
    // The second discover passes over a card of mana value 7 and is the turn's last.
    vortex_and_curator(
        "Curator of Sun's Creation discovers again for the same value, once",
        &[LIONS, MOTHER_LODE, GIANT, names::PLAINS],
    )
    .interaction(&[VORTEX, DREADMAW, MOTHER_LODE, GIANT, LIONS])
    .actions(&[
        ME.casts(DREADMAW),
        stack(2),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, LIONS, 1),
        stack(2),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, GIANT),
        stack(2),
        ME.has(Zone::Library, MOTHER_LODE, 1),
        Resolve,
        ME.controls(GIANT, 1),
        stack(1),
    ]),
    vortex_and_curator(
        "Curator of Sun's Creation triggers though only lands were exiled",
        &[names::ISLAND, names::PLAINS],
    )
    .interaction(&[VORTEX, DREADMAW])
    .actions(&[
        ME.casts(DREADMAW),
        stack(2),
        Resolve,
        stack(2),
        ME.has_cards(Zone::Library, 2),
        Resolve,
        stack(1),
    ]),
    // The Bears' owner discovers, so of the two Curators only theirs triggers.
    Scenario::new("Curator of Sun's Creation triggers only for its controller's discover")
        .interaction(&[JUSTICE, LIONS])
        .battlefield(P0, &[CURATOR, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[JUSTICE])
        .library(P0, &[LIONS])
        .battlefield(P1, &[CURATOR, BEARS])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(JUSTICE),
            ME.targets(BEARS),
            Resolve,
            THEM.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Hand, BEARS, 1),
            stack(1),
            Resolve,
            stack(0),
            ME.has(Zone::Library, LIONS, 1),
        ]),
];

/// P0 casts Hit the Mother Lode with `library`.
const fn mother_lode(title: &'static str, library: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[names::MOUNTAIN; 7])
        .hand(P0, &[MOTHER_LODE])
        .library(P0, library)
}

/// "Discover 10. If the discovered card's mana value is less than 10, create a number of tapped
/// Treasure tokens equal to the difference." It is the discovered card "regardless of whether it
/// was cast or put into a player’s hand" ([CR 701.57c]).
///
/// [CR 701.57c]: https://yawgatog.com/resources/magic-rules/#R70157c
const DIFFERENCE: &[Scenario] = &[
    mother_lode(
        "Hit the Mother Lode makes the Treasures while the card it casts is on the stack",
        &[names::PLAINS, GIANT, LIONS],
    )
    .interaction(&[GIANT, LIONS])
    .actions(&[
        ME.casts(MOTHER_LODE),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, GIANT),
        stack(1),
        ME.controls(TREASURE, 6),
        ME.tapped(TREASURE, 6),
        Resolve,
        ME.controls(GIANT, 1),
    ]),
    mother_lode(
        "Hit the Mother Lode makes Treasures for a card put into the hand",
        &[LIONS, names::PLAINS],
    )
    .interaction(&[LIONS])
    .actions(&[
        ME.casts(MOTHER_LODE),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, LIONS, 1),
        ME.controls(TREASURE, 9),
    ]),
    // The final card exiled is a land, whose mana value of 0 makes it the discovered card.
    mother_lode(
        "Hit the Mother Lode makes ten Treasures when the library holds only lands",
        &[names::PLAINS, names::ISLAND],
    )
    .actions(&[
        ME.casts(MOTHER_LODE),
        Resolve,
        ME.has_cards(Zone::Library, 2),
        ME.controls(TREASURE, 10),
        ME.tapped(TREASURE, 10),
    ]),
    mother_lode(
        "Hit the Mother Lode makes no Treasures with an empty library",
        &[],
    )
    .actions(&[ME.casts(MOTHER_LODE), Resolve, ME.controls(TREASURE, 0)]),
    mother_lode(
        "Hit the Mother Lode makes no Treasures for a card of mana value 10",
        &[names::ULAMOG_THE_DEFILER, names::PLAINS],
    )
    .interaction(&[names::ULAMOG_THE_DEFILER])
    .actions(&[
        ME.casts(MOTHER_LODE),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, names::ULAMOG_THE_DEFILER, 1),
        ME.controls(TREASURE, 0),
    ]),
    // "The mana value of a split card is determined by the combined mana cost of its two halves."
    mother_lode(
        "Hit the Mother Lode counts both halves of a split card",
        &[names::FIRE_ICE, names::PLAINS],
    )
    .interaction(&[names::FIRE_ICE])
    .actions(&[
        ME.casts(MOTHER_LODE),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, names::FIRE_ICE, 1),
        ME.controls(TREASURE, 6),
    ]),
];

/// "The owner of target artifact or creature with mana value 1 or greater shuffles it into their
/// library. Then that player discovers X, where X is its mana value." The permanent is read as it
/// last was on the battlefield ([CR 608.2h]): "if the effect has moved it from a public zone to a
/// hidden zone, the effect uses the object’s last known information."
///
/// The library holds nothing else of mana value 2 or less, so the discovered card is the same
/// whatever the order after the shuffle.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const OWNER: &[Scenario] = &[
    Scenario::new("The owner of what Zoyowa's Justice shuffles in casts the card they discover")
        .interaction(&[GIANT])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[JUSTICE])
        .library(P0, &[LIONS])
        .battlefield(P1, &[BEARS])
        .library(P1, &[GIANT, names::PLAINS, GIANT])
        .actions(&[
            ME.casts(JUSTICE),
            Resolve,
            THEM.chooses(DecisionKind::CastOffer, BEARS),
            stack(1),
            THEM.has(Zone::Library, GIANT, 2),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.has(Zone::Library, LIONS, 1),
        ]),
    Scenario::new("The owner of a stolen creature discovers for Zoyowa's Justice")
        .interaction(&[names::HIJACK])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[JUSTICE, names::HIJACK])
        .library(P0, &[LIONS])
        .battlefield(P1, &[BEARS])
        .library(P1, &[names::PLAINS])
        .actions(&[
            ME.casts(names::HIJACK),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(JUSTICE),
            Resolve,
            THEM.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Library, LIONS, 1),
        ]),
    // Unsummon returns the Bears, so the token is all that Zoyowa's Justice can target.
    Scenario::new("The owner of a token shuffled in discovers its mana value")
        .interaction(&[names::CACKLING_COUNTERPART, names::UNSUMMON, LIONS])
        .battlefield(
            P0,
            &[
                BEARS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::CACKLING_COUNTERPART, names::UNSUMMON, JUSTICE])
        .library(P0, &[LIONS, names::PLAINS])
        .actions(&[
            ME.casts(names::CACKLING_COUNTERPART),
            Resolve,
            ME.controls(BEARS, 2),
            ME.casts(names::UNSUMMON),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.casts(JUSTICE),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(BEARS, 0),
            ME.has(Zone::Library, BEARS, 0),
        ]),
    // A card in a shared library has no owner, so its owner is who owned it on the battlefield.
    Scenario::new("The owner of a creature shuffled into a shared library discovers")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[JUSTICE])
        .battlefield(P1, &[BEARS])
        .shared_library(&[names::PLAINS])
        .actions(&[
            ME.casts(JUSTICE),
            Resolve,
            THEM.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Nobody discovers when the target of Zoyowa's Justice has left")
        .interaction(&[names::UNSUMMON, LIONS])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[JUSTICE])
        .battlefield(P1, &[BEARS, names::ISLAND])
        .hand(P1, &[names::UNSUMMON])
        .library(P1, &[LIONS])
        .actions(&[
            ME.casts(JUSTICE),
            THEM.casts(names::UNSUMMON),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            // With nobody able to act, Zoyowa's Justice resolves too, and does nothing.
            stack(0),
            THEM.has(Zone::Library, LIONS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CURATOR, AGAIN),
    (MOTHER_LODE, DIFFERENCE),
    (JUSTICE, OWNER),
];
