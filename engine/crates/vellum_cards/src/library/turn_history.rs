//! What happened earlier in the turn, as an amount or a condition reads it when an ability
//! triggers and resolves ([CR 608.2i]): "Some effects look back in time and require information
//! about previous game states and actions rather than considering the current game state." The
//! cards a player discarded, the creatures that entered under their control, and the spells of a
//! kind that they cast.
//!
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GOBLIN: &str = names::GREEN_GOBLIN_REVENANT;
const SPIDER_UK: &str = names::SPIDER_UK;
const RHINO: &str = names::RHINO_BARRELING_BRUTE;
const COUNTER: &str = props::INSTANT.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// Attack with `card` in the first turn, up to the trigger on the stack.
const fn attacks(card: &'static str) -> [Action; 4] {
    [
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(card),
        advance_to(1, TurnStep::DeclareAttackers),
    ]
}

const GOBLIN_ATTACKS: [Action; 4] = attacks(GOBLIN);
const RHINO_ATTACKS: [Action; 4] = attacks(RHINO);

/// "For each card you've discarded this turn": one discarded to pay a cost earlier in the turn,
/// and one that madness exiles instead of putting it into a graveyard ([CR 702.35a]).
///
/// [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a
const CARDS_DISCARDED: &[Scenario] = &[
    Scenario::new("Green Goblin, Revenant counts a card discarded earlier in the turn")
        .interaction(&[names::THRILL_OF_POSSIBILITY])
        .battlefield(P0, &[GOBLIN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::THRILL_OF_POSSIBILITY, names::FOREST])
        .library(P0, &[names::SWAMP; 8])
        .actions(&[
            ME.casts(names::THRILL_OF_POSSIBILITY),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            GOBLIN_ATTACKS[0],
            GOBLIN_ATTACKS[1],
            GOBLIN_ATTACKS[2],
            GOBLIN_ATTACKS[3],
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Green Goblin, Revenant counts a card that madness exiled")
        .interaction(&[names::BASKING_ROOTWALLA])
        .battlefield(P0, &[GOBLIN])
        .hand(P0, &[names::BASKING_ROOTWALLA])
        .library(P0, &[names::SWAMP; 4])
        .actions(&[
            GOBLIN_ATTACKS[0],
            GOBLIN_ATTACKS[1],
            GOBLIN_ATTACKS[2],
            GOBLIN_ATTACKS[3],
            Resolve,
            ME.has(Zone::Exile, names::BASKING_ROOTWALLA, 1),
            // The madness ability asks as it resolves whether to cast the card.
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, names::BASKING_ROOTWALLA, 1),
            ME.has(Zone::Hand, names::SWAMP, 1),
        ]),
];

/// "If two or more creatures entered the battlefield under your control this turn": a creature
/// that has died since counts, and one creature is not enough.
const CREATURES_ENTERED: &[Scenario] = &[
    Scenario::new("Spider-UK counts a creature that entered and died this turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[SPIDER_UK, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS, THOPTER])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.controls(BEARS, 0),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.life(22),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("One creature entering is not enough for Spider-UK")
        .battlefield(P0, &[SPIDER_UK])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
];

/// "If you've cast a spell with mana value 4 or greater this turn": a spell that was countered was
/// cast, X counts for the mana value of the spell ([CR 202.3e]), and a cheaper spell does not.
///
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
const SPELLS_CAST: &[Scenario] = &[
    Scenario::new("A countered spell with mana value 4 counts for Rhino, Barreling Brute")
        .interaction(&[names::JUGGERNAUT])
        .battlefield(
            P0,
            &[
                RHINO,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::JUGGERNAUT])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(names::JUGGERNAUT),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, names::JUGGERNAUT, 1),
            RHINO_ATTACKS[0],
            RHINO_ATTACKS[1],
            RHINO_ATTACKS[2],
            RHINO_ATTACKS[3],
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Blaze for 3 has mana value 4 for Rhino, Barreling Brute")
        .interaction(&[names::BLAZE])
        .battlefield(
            P0,
            &[
                RHINO,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::BLAZE])
        .actions(&[
            ME.casts(names::BLAZE),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            RHINO_ATTACKS[0],
            RHINO_ATTACKS[1],
            RHINO_ATTACKS[2],
            RHINO_ATTACKS[3],
            stack(1),
        ]),
    Scenario::new("A spell with mana value 2 does nothing for Rhino, Barreling Brute")
        .battlefield(P0, &[RHINO, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            RHINO_ATTACKS[0],
            RHINO_ATTACKS[1],
            RHINO_ATTACKS[2],
            RHINO_ATTACKS[3],
            stack(0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GOBLIN, CARDS_DISCARDED),
    (SPIDER_UK, CREATURES_ENTERED),
    (RHINO, SPELLS_CAST),
];
