//! Sorceries whose modes cost pawprints ([CR 700.2i]) and do what other instructions do
//! not: destroy every permanent of a card type chosen as the spell resolves, and grant a
//! triggered ability that lasts "until the end of your next turn".
//!
//! [CR 700.2i]: https://yawgatog.com/resources/magic-rules/#R7002i

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::tokens::TREASURE_TOKEN;
use crate::{names, props};

const GATHERING: &str = names::SEASON_OF_GATHERING;
const WEAVING: &str = names::SEASON_OF_WEAVING;
const BOLD: &str = names::SEASON_OF_THE_BOLD;
const CREATURE: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::COLORLESS_CREATURE.card;
const ARTIFACT: &str = props::EQUIPMENT.card;
const ENCHANTMENT: &str = names::GLORIOUS_ANTHEM;
const SAMBAR: &str = props::VANILLA.card;

/// The caster chooses the mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// The caster chooses no more modes.
const NO_MORE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

/// Season of Gathering: a +1/+1 counter with vigilance and trample for one pawprint, "Choose
/// artifact or enchantment. Destroy all permanents of the chosen type" for two, and cards for
/// the greatest power for three.
pub const GATHERINGS: &[Scenario] = &[
    Scenario::new("Season of Gathering counters a creature and draws for its power")
        .library(P0, &[names::ISLAND; 5])
        .hand(P0, &[GATHERING])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                CREATURE,
            ],
        )
        .actions(&[
            ME.casts(GATHERING),
            mode(0),
            // One pawprint is left after the third mode, and no later mode costs so little.
            mode(2),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
            ME.has_cards(Zone::Hand, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CREATURE),
            ME.tapped(CREATURE, 0),
        ]),
    Scenario::new("Season of Gathering destroys artifacts and then enchantments")
        .interaction(&[ENCHANTMENT])
        .hand(P0, &[GATHERING])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ARTIFACT,
            ],
        )
        .battlefield(P1, &[ARTIFACT, ENCHANTMENT, CREATURE])
        .actions(&[
            ME.casts(GATHERING),
            mode(1),
            mode(1),
            Resolve,
            ME.chooses_named("Artifact"),
            ME.chooses_named("Enchantment"),
            ME.controls(ARTIFACT, 0),
            THEM.controls(ARTIFACT, 0),
            THEM.controls(ENCHANTMENT, 0),
            THEM.controls(CREATURE, 1),
        ]),
];

/// Season of Weaving: a card for one pawprint, a copy of an artifact or creature of yours for
/// two, and every nonland, nontoken permanent returned for three.
pub const WEAVINGS: &[Scenario] = &[
    Scenario::new("Season of Weaving draws a card and copies a creature")
        .interaction(&[ARTIFACT])
        .hand(P0, &[WEAVING])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                CREATURE,
                ARTIFACT,
            ],
        )
        .actions(&[
            ME.casts(WEAVING),
            mode(0),
            mode(1),
            NO_MORE,
            Resolve,
            ME.picks(CREATURE),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(CREATURE, 2),
        ]),
    Scenario::new("Season of Weaving copies a creature and returns all but the token")
        .interaction(&[ENCHANTMENT])
        .hand(P0, &[WEAVING])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                CREATURE,
            ],
        )
        .battlefield(P1, &[SAMBAR, ENCHANTMENT])
        .actions(&[
            ME.casts(WEAVING),
            mode(1),
            mode(2),
            Resolve,
            ME.controls(CREATURE, 1),
            ME.has(Zone::Hand, CREATURE, 1),
            ME.controls(names::ISLAND, 6),
            THEM.has(Zone::Hand, SAMBAR, 1),
            THEM.has(Zone::Hand, ENCHANTMENT, 1),
        ]),
];

/// Season of the Bold: a tapped Treasure for one pawprint, two exiled cards to play for two,
/// and for three "Until the end of your next turn, whenever you cast a spell, Season of the
/// Bold deals 2 damage to up to one target creature."
pub const BOLDS: &[Scenario] = &[
    Scenario::new("Season of the Bold creates five tapped Treasures")
        .hand(P0, &[BOLD])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .actions(&[
            ME.casts(BOLD),
            mode(0),
            mode(0),
            mode(0),
            mode(0),
            mode(0),
            Resolve,
            ME.controls(TREASURE_TOKEN, 5),
            ME.tapped(TREASURE_TOKEN, 5),
        ]),
    Scenario::new("Season of the Bold lets the exiled cards be played next turn")
        .hand(P0, &[BOLD])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .library(P0, &[FLIER, names::MOUNTAIN, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(BOLD),
            mode(1),
            NO_MORE,
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(names::MOUNTAIN),
            ME.casts(FLIER),
            Resolve,
            ME.controls(names::MOUNTAIN, 6),
            ME.controls(FLIER, 1),
        ]),
    Scenario::new("Season of the Bold deals damage for spells until the end of the next turn")
        .interaction(&[ARTIFACT])
        .hand(P0, &[BOLD, ARTIFACT, ARTIFACT, ARTIFACT])
        .library(P0, &[names::ISLAND; 5])
        .library(P1, &[names::ISLAND; 5])
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .battlefield(P1, &[CREATURE; 3])
        .actions(&[
            ME.casts(BOLD),
            mode(2),
            Resolve,
            ME.casts(ARTIFACT),
            ME.target_count(1),
            stack(2),
            Resolve,
            THEM.controls(CREATURE, 2),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ARTIFACT),
            ME.target_count(1),
            stack(2),
            Resolve,
            THEM.controls(CREATURE, 1),
            Resolve,
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PrecombatMain),
            ME.casts(ARTIFACT),
            stack(1),
            Resolve,
            THEM.controls(CREATURE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(GATHERING, GATHERINGS), (WEAVING, WEAVINGS), (BOLD, BOLDS)];
