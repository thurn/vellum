//! Scenarios for cards exiled from the top of a library by an amount the spell itself settles: as
//! many as the excess damage it dealt ([CR 120.10]), which may be played for two turns, and until
//! their total mana value reaches a number, any of which may be cast at once ([CR 608.2g]). The
//! second spell has paradigm ([CR 702.192a]), so it is also cast again on later turns.
//!
//! [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
//! [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
//! [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Pick, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AGONY: &str = names::ARCHAICS_AGONY;
const CAPSTONE: &str = names::IMPROVISATION_CAPSTONE;
const DISSERTATION: &str = names::DECORUM_DISSERTATION;

/// "Prevent the next 3 damage that would be dealt to any target this turn" is its second mode.
const SALVE: &str = names::HEALING_SALVE;
/// "Instant and sorcery spells you control have deathtouch."
const PESTILENT: &str = names::PESTILENT_SPIRIT;
/// "Counter target creature spell."
const SCATTER: &str = names::ESSENCE_SCATTER;
const WALK: &str = names::TIME_WALK;

/// A 2/2 for {1}{G}.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1 for {1}{U}.
const SAMBAR: &str = props::VANILLA.card;
/// A flier with mana value 3, one short of the total that stops the exiling.
const GEIST: &str = props::FLIER.card;
/// A 4/4.
const BALOTH: &str = names::RUMBLING_BALOTH;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Lands that pay {4}{R} with mana of all five colors.
const FIVE_COLORS: &[&str] = &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];

/// The player may not cast the card from exile.
const fn cant_cast_from_exile(card: &'static str) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        card,
        zone: Zone::Exile,
        available: false,
    })
}

/// "Exile cards from the top of your library equal to the excess damage dealt to that creature this
/// way. You may play those cards until the end of your next turn."
const EXCESS_EXILES: &[Scenario] = &[
    Scenario::new(
        "five colors deal a 2/2 three excess damage, and the cards last through next turn",
    )
    .battlefield(P0, FIVE_COLORS)
    .battlefield(P1, &[BEARS])
    .hand(P0, &[AGONY])
    .library(P0, &[FOREST, SAMBAR, BALOTH, SWAMP, SWAMP, SWAMP, SWAMP])
    .library(P1, &[ISLAND; 5])
    .actions(&[
        ME.casts(AGONY),
        Resolve,
        THEM.has(Zone::Graveyard, BEARS, 1),
        ME.has_cards(Zone::Exile, 3),
        ME.has_cards(Zone::Library, 4),
        ME.plays(FOREST),
        ME.controls(FOREST, 2),
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(SAMBAR),
        Resolve,
        ME.controls(SAMBAR, 1),
        advance_to(5, TurnStep::PrecombatMain),
        ME.has(Zone::Exile, BALOTH, 1),
        cant_cast_from_exile(BALOTH),
    ]),
    Scenario::new("exactly lethal damage has no excess, so nothing is exiled")
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BALOTH])
        .hand(P0, &[AGONY])
        .library(P0, &[FOREST; 5])
        .actions(&[
            ME.casts(AGONY),
            Resolve,
            THEM.has(Zone::Graveyard, BALOTH, 1),
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 5),
        ]),
    Scenario::new("damage that was prevented is no part of the excess")
        .interaction(&[SALVE])
        .battlefield(P0, FIVE_COLORS)
        .battlefield(P1, &[SAMBAR, PLAINS])
        .hand(P0, &[AGONY])
        .hand(P1, &[SALVE])
        .library(P0, &[FOREST; 5])
        .actions(&[
            ME.casts(AGONY),
            THEM.casts(SALVE),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            THEM.targets(SAMBAR),
            // The prevention has resolved by itself.
            Resolve,
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            ME.has_cards(Zone::Exile, 1),
            ME.has_cards(Zone::Library, 4),
        ]),
    Scenario::new("with deathtouch, all the damage but 1 is excess")
        .interaction(&[PESTILENT])
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST, PESTILENT])
        .battlefield(P1, &[BALOTH])
        .hand(P0, &[AGONY])
        .library(P0, &[FOREST; 6])
        .actions(&[
            ME.casts(AGONY),
            ME.targets(BALOTH),
            Resolve,
            THEM.has(Zone::Graveyard, BALOTH, 1),
            ME.has_cards(Zone::Exile, 4),
            ME.has_cards(Zone::Library, 2),
        ]),
];

/// "Exile cards from the top of your library until you exile cards with total mana value 4 or
/// greater. You may cast any number of spells from among them without paying their mana costs."
const CAST_FROM_AMONG: &[Scenario] = &[
    Scenario::new("the first spell cast is a target for the second, and the land stays in exile")
        .interaction(&[SCATTER])
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[CAPSTONE])
        .library(P0, &[FOREST, BEARS, SCATTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CAPSTONE),
            Resolve,
            ME.has_cards(Zone::Library, 2),
            // The Bears and declining: no creature spell is on the stack to counter.
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            ME.chooses(DecisionKind::CastOffer, SCATTER),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, SCATTER, 1),
            ME.has(Zone::Exile, FOREST, 1),
            ME.has(Zone::Exile, CAPSTONE, 1),
        ]),
    Scenario::new("the spells are cast in the order their caster likes")
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[CAPSTONE])
        .library(P0, &[BEARS, SAMBAR, ISLAND])
        .actions(&[
            ME.casts(CAPSTONE),
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 3),
            ME.chooses(DecisionKind::CastOffer, SAMBAR),
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(SAMBAR, 0),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("after one spell its caster may stop, and the other card stays in exile")
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[CAPSTONE])
        .library(P0, &[GEIST, SAMBAR, ISLAND])
        .actions(&[
            ME.casts(CAPSTONE),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GEIST),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            Resolve,
            ME.controls(GEIST, 1),
            ME.has(Zone::Exile, SAMBAR, 1),
            cant_cast_from_exile(SAMBAR),
        ]),
    Scenario::new(
        "a library with too little mana value is exiled whole, and no spell need be cast",
    )
    .battlefield(P0, &[MOUNTAIN; 7])
    .hand(P0, &[CAPSTONE])
    .library(P0, &[FOREST, BEARS, ISLAND])
    .actions(&[
        ME.casts(CAPSTONE),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has_cards(Zone::Library, 0),
        ME.has(Zone::Exile, BEARS, 1),
        ME.has_cards(Zone::Exile, 4),
    ]),
];

/// "You may cast a copy of it from exile without paying its mana cost at the beginning of each of
/// your first main phases."
const CAST_AGAIN: &[Scenario] = &[
    Scenario::new(
        "the copy exiles more cards on an extra turn, and adds no trigger for later turns",
    )
    .interaction(&[WALK])
    .battlefield(
        P0,
        &[
            MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND,
        ],
    )
    .hand(P0, &[CAPSTONE, WALK])
    .library(
        P0,
        &[BEARS, BEARS, FOREST, SAMBAR, SAMBAR, FOREST, FOREST, FOREST],
    )
    .library(P1, &[ISLAND; 5])
    .actions(&[
        ME.casts(CAPSTONE),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Exile, BEARS, 2),
        ME.casts(WALK),
        Resolve,
        // The extra turn.
        advance_to(2, TurnStep::PrecombatMain),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, CAPSTONE),
        Resolve,
        ME.has(Zone::Exile, SAMBAR, 2),
        ME.chooses(DecisionKind::CastOffer, SAMBAR),
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        Resolve,
        ME.controls(SAMBAR, 1),
        ME.has(Zone::Exile, CAPSTONE, 1),
        // One trigger, though the spell has resolved twice.
        advance_to(4, TurnStep::PrecombatMain),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        stack(0),
        ME.has(Zone::Exile, CAPSTONE, 1),
    ]),
    Scenario::new("two Lessons with different names each offer a copy")
        .interaction(&[DISSERTATION])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP,
                SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[CAPSTONE, DISSERTATION])
        .library(P0, &[BEARS, BEARS, FOREST, SAMBAR, SAMBAR, FOREST])
        .library(P1, &[ISLAND; 8])
        .actions(&[
            ME.casts(CAPSTONE),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.casts(DISSERTATION),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            // With no land left to play, the opponent's turn ends by itself.
            advance_to(2, TurnStep::PrecombatMain),
            THEM.plays(ISLAND),
            // The first trigger put on the stack resolves last.
            ME.chooses(DecisionKind::TriggerOrder, CAPSTONE),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DISSERTATION),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, CAPSTONE),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Exile, SAMBAR, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AGONY, EXCESS_EXILES),
    (CAPSTONE, CAST_FROM_AMONG),
    (CAPSTONE, CAST_AGAIN),
];
