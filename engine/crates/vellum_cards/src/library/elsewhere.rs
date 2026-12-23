//! Playing cards from somewhere other than the hand: the trigger on it and the question whether
//! it happened this turn ([CR 601.2a]): "a player first moves that card (or that copy of a card)
//! from where it is to the stack". Also a permission that lasts as long as its source is
//! controlled ([CR 611.2b]), a cast that waits for its player's fourth turn, permanents the
//! "legend rule" doesn't apply to ([CR 704.5j]) and a copy of a permanent spell ([CR 707.10f]).
//!
//! [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
//! [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
//! [CR 707.10f]: https://yawgatog.com/resources/magic-rules/#R70710f

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names::{
    ALUREN, CAELORNA_CORAL_TYRANT as CAELORNA, CRUCIBLE_OF_WORLDS as CRUCIBLE, FOREST, GEISTFLAME,
    GRIZZLY_BEARS as BEARS, GWEN_STACY as GWEN, ISLAND, LIGHTNING_BOLT as BOLT, MOUNTAIN, PLAINS,
    RECKLESS_IMPULSE as IMPULSE, SHADOW_OF_THE_GOBLIN as SHADOW,
    SPIDER_GWEN_FREE_SPIRIT as FREE_SPIRIT, SPIDER_MAN_2099, SPIDER_VERSE, STRIKE_IT_RICH as RICH,
    TIME_WALK, UNSUMMON, WINGS_OF_VELIS_VEL as WINGS,
};

const TREASURE: &str = "Treasure Token";

const GHOST: &str = "Ghost-Spider";

/// P0 casts `card` from their graveyard for its flashback cost.
const fn flashback(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

const PLAYED: &[Scenario] = &[
    Scenario::new("A land and a spell from the graveyard trigger, and a spell from hand doesn't")
        .interaction(&[CRUCIBLE, BOLT, RICH])
        .battlefield(
            P0,
            &[
                CRUCIBLE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[FOREST, RICH])
        .hand(P0, &[SHADOW, BOLT])
        .actions(&[
            ME.casts(SHADOW),
            Resolve,
            ME.plays(FOREST),
            stack(1),
            Resolve,
            THEM.life(19),
            flashback(RICH),
            stack(2),
            Resolve,
            THEM.life(18),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("An opponent's spell from the graveyard doesn't trigger")
        .interaction(&[RICH])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SHADOW])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P1, &[RICH])
        .actions(&[
            Action::Cast {
                player: P1,
                card: RICH,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            stack(1),
            Resolve,
            THEM.life(20),
            ME.life(20),
        ]),
];

const FOURTH_TURN: &[Scenario] = &[
    Scenario::new("Spider-Man 2099 waits for his player's fourth turn")
        .interaction(&[BOLT])
        .at(5, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, MOUNTAIN])
        .hand(P0, &[SPIDER_MAN_2099, BOLT])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            // Passing, or casting Lightning Bolt.
            ME.deciding(DecisionKind::Priority, 2),
            advance_to(7, TurnStep::PrecombatMain),
            ME.casts(SPIDER_MAN_2099),
            Resolve,
            ME.controls(SPIDER_MAN_2099, 1),
        ]),
    Scenario::new("An extra turn counts toward the turns Spider-Man 2099 waits for")
        .at(5, P0, TurnStep::PrecombatMain)
        .interaction(&[TIME_WALK])
        .battlefield(P0, &[ISLAND, MOUNTAIN])
        .hand(P0, &[SPIDER_MAN_2099, TIME_WALK])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(TIME_WALK),
            Resolve,
            advance_to(6, TurnStep::PrecombatMain),
            ME.casts(SPIDER_MAN_2099),
            Resolve,
            ME.controls(SPIDER_MAN_2099, 1),
        ]),
    Scenario::new("Spider-Man 2099 may be cast in an opponent's early turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[ALUREN])
        .battlefield(P0, &[ALUREN])
        .hand(P0, &[SPIDER_MAN_2099])
        .actions(&[
            Action::Cast {
                player: P0,
                card: SPIDER_MAN_2099,
                face: FaceIx::FRONT,
                costs: Castings::FREE,
            },
            ME.controls(SPIDER_MAN_2099, 1),
        ]),
    Scenario::new("Spider-Man 2099 deals damage after a spell from the graveyard")
        .interaction(&[RICH])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[SPIDER_MAN_2099, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[RICH])
        .actions(&[
            flashback(RICH),
            Resolve,
            ME.passes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Spider-Man 2099 deals his damage to a creature after a land from exile")
        .interaction(&[IMPULSE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[SPIDER_MAN_2099, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[IMPULSE])
        .library(P0, &[FOREST, FOREST, PLAINS])
        .actions(&[
            ME.casts(IMPULSE),
            Resolve,
            ME.plays(FOREST),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Spider-Man 2099 does nothing at the end of an opponent's turn")
        .at(2, P1, TurnStep::PostcombatMain)
        .interaction(&[GEISTFLAME])
        .battlefield(
            P0,
            &[SPIDER_MAN_2099, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .graveyard(P0, &[GEISTFLAME])
        .library(P0, &[PLAINS; 2])
        .actions(&[
            flashback(GEISTFLAME),
            ME.targets_player(THEM),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.life(19),
        ]),
    Scenario::new("Spider-Man 2099 deals no damage after a spell from hand")
        .interaction(&[RICH])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[SPIDER_MAN_2099, MOUNTAIN])
        .hand(P0, &[RICH])
        .actions(&[
            ME.casts(RICH),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.life(20),
        ]),
];

const CONTROLLED: &[Scenario] = &[
    Scenario::new("Gwen Stacy's card is played on a later turn, after she transformed")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, PLAINS])
        .hand(P0, &[GWEN])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(GWEN),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, FOREST, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(GWEN, 1),
            Resolve,
            ME.pt(GHOST, 4, 4),
            ME.plays(FOREST),
            ME.has(Zone::Exile, FOREST, 0),
            stack(1),
            Resolve,
            ME.pt(GHOST, 5, 5),
        ]),
    Scenario::new("Gwen Stacy in exile may be cast as Ghost-Spider")
        .interaction(&[IMPULSE])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, PLAINS,
            ],
        )
        .hand(P0, &[IMPULSE])
        .library(P0, &[GWEN, FOREST, FOREST])
        .actions(&[
            ME.casts(IMPULSE),
            Resolve,
            ME.casts_face(GWEN, FaceIx::BACK),
            Resolve,
            ME.pt(GHOST, 4, 4),
            stack(0),
        ]),
    Scenario::new("Ghost-Spider removes two counters and grows with a spell from exile")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(GWEN)
                    .transformed()
                    .counters(CounterKind::PlusOne, 2),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT])
        .library(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.activates(GHOST, 1),
            ME.pt(GHOST, 4, 4),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.casts(BEARS),
            stack(2),
            Resolve,
            ME.pt(GHOST, 5, 5),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.pt(GHOST, 5, 5),
        ]),
    Scenario::new("Ghost-Spider's card can't be played on a later turn")
        .permanents(
            P0,
            &[Permanent::new(GWEN)
                .transformed()
                .counters(CounterKind::PlusOne, 2)],
        )
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(GHOST, 1),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            // Passing, or playing the Island drawn.
            ME.deciding(DecisionKind::Priority, 2),
            ME.has(Zone::Exile, FOREST, 1),
        ]),
    Scenario::new("Ghost-Spider ignores a spell an opponent casts from exile")
        .interaction(&[IMPULSE])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(GWEN).transformed()])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .hand(P1, &[IMPULSE])
        .library(P1, &[BEARS, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(IMPULSE),
            Resolve,
            THEM.casts(BEARS),
            stack(1),
            Resolve,
            ME.pt(GHOST, 4, 4),
        ]),
    Scenario::new("Gwen Stacy's card stays in exile once she has left the battlefield")
        .interaction(&[BOLT, UNSUMMON])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND])
        .hand(P0, &[GWEN, UNSUMMON, BOLT])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.casts(GWEN),
            Resolve,
            Resolve,
            // Passing, playing the Forest, or casting Unsummon or Lightning Bolt.
            ME.deciding(DecisionKind::Priority, 4),
            ME.casts(UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, GWEN, 1),
            ME.has(Zone::Exile, FOREST, 1),
            // Passing, or casting Lightning Bolt.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

const LEGENDS: &[Scenario] = &[
    Scenario::new("Spider-Verse lets its controller keep two of one legendary Spider")
        .interaction(&[FREE_SPIRIT])
        .battlefield(
            P0,
            &[SPIDER_VERSE, FREE_SPIRIT, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[FREE_SPIRIT])
        .actions(&[ME.casts(FREE_SPIRIT), Resolve, ME.controls(FREE_SPIRIT, 2)]),
    Scenario::new("An opponent's Spider-Verse doesn't keep two of one legendary Spider")
        .interaction(&[FREE_SPIRIT])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[SPIDER_VERSE])
        .hand(P0, &[FREE_SPIRIT, FREE_SPIRIT])
        .actions(&[
            ME.casts(FREE_SPIRIT),
            Resolve,
            ME.casts(FREE_SPIRIT),
            Resolve,
            ME.controls(FREE_SPIRIT, 1),
        ]),
    // "If, while you control Spider-Verse, you also control a legendary Spider permanent and a
    // single legendary non-Spider permanent with the same name, the legend rule will not cause
    // you to put either one into your graveyard." With a second non-Spider, "the legend rule
    // applies to only the non-Spider permanents" (Gatherer, 2025-09-19). Wings of Velis Vel
    // makes the first Caelorna a Spider.
    Scenario::new("A legendary Spider doesn't count against its namesakes that aren't Spiders")
        .interaction(&[WINGS])
        .battlefield(
            P0,
            &[
                SPIDER_VERSE,
                CAELORNA,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[WINGS, CAELORNA, CAELORNA])
        .actions(&[
            ME.casts(WINGS),
            Resolve,
            ME.casts(CAELORNA),
            Resolve,
            ME.controls(CAELORNA, 2),
            ME.casts(CAELORNA),
            Resolve,
            ME.controls(CAELORNA, 2),
            ME.has(Zone::Graveyard, CAELORNA, 1),
        ]),
];

const COPIED: &[Scenario] = &[
    Scenario::new("Spider-Verse copies one spell from the graveyard each turn")
        .interaction(&[RICH, TREASURE])
        .battlefield(
            P0,
            &[
                SPIDER_VERSE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .graveyard(P0, &[RICH, RICH])
        .actions(&[
            flashback(RICH),
            stack(2),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(TREASURE, 2),
            flashback(RICH),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 3),
        ]),
    // "Any instances of the ability already on the stack when you choose to copy a spell will
    // have no effect" (Gatherer, 2025-09-19).
    Scenario::new("Spider-Verse's other trigger on the stack does nothing after a copy")
        .interaction(&[GEISTFLAME, RICH, TREASURE])
        .battlefield(
            P0,
            &[
                SPIDER_VERSE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .graveyard(P0, &[RICH, GEISTFLAME])
        .actions(&[
            flashback(RICH),
            flashback(GEISTFLAME),
            ME.targets_player(THEM),
            stack(4),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            Resolve,
            THEM.life(18),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    Scenario::new("A copy of a creature spell from exile becomes a token with haste")
        .interaction(&[IMPULSE])
        .battlefield(P0, &[SPIDER_VERSE, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[IMPULSE])
        .library(P0, &[BEARS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(IMPULSE),
            Resolve,
            ME.casts(BEARS),
            stack(2),
            Resolve,
            ME.yes(),
            Resolve,
            Resolve,
            ME.controls(BEARS, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    // A copy is put on the stack, not cast, so it triggers nothing.
    Scenario::new("A copy of a spell from the graveyard isn't cast from anywhere")
        .interaction(&[SHADOW, RICH, TREASURE])
        .battlefield(P0, &[SPIDER_VERSE, SHADOW, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[RICH])
        .actions(&[
            flashback(RICH),
            ME.chooses(DecisionKind::TriggerOrder, SHADOW),
            stack(3),
            Resolve,
            ME.yes(),
            stack(3),
            Resolve,
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            THEM.life(19),
            ME.controls(TREASURE, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SHADOW, PLAYED),
    (SPIDER_MAN_2099, FOURTH_TURN),
    (GWEN, CONTROLLED),
    (SPIDER_VERSE, LEGENDS),
    (SPIDER_VERSE, COPIED),
];
