//! Rules-library scenarios for ways of casting that a card gives other cards: delve for every
//! spell of a player, harmonize and suspend for one card, a next spell that can't be countered,
//! and several spells cast one after another as an ability resolves.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const TEVAL: &str = names::TEVAL_ARBITER_OF_VIRTUE;
const SONGCRAFTER: &str = names::SONGCRAFTER_MAGE;
const TAIGAM: &str = names::TAIGAM_MASTER_OPPORTUNIST;
const VILLAGE: &str = names::MISTRISE_VILLAGE;
const KOTIS: &str = names::KOTIS_THE_FANGKEEPER;
const DIVINATION: &str = names::DIVINATION;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = props::INSTANT.card;

/// A cast from the graveyard for the harmonize an effect gave the card.
const fn harmonizes(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::GRANTED_HARMONIZE,
    }
}

/// Spells a player casts have delve ([CR 702.66a](https://yawgatog.com/resources/magic-rules/#R70266a)):
/// one Island and two cards of the graveyard pay {2}{U}. The spell's mana value stays 3.
pub const DELVE: &[Scenario] =
    &[
        Scenario::new("Divination is cast for one Island and two exiled cards under Teval")
            .interaction(&[DIVINATION])
            .battlefield(P0, &[TEVAL, names::ISLAND])
            .graveyard(P0, &[BEARS, BEARS])
            .hand(P0, &[DIVINATION])
            .library(P0, &[names::ISLAND; 5])
            .actions(&[
                ME.casts(DIVINATION),
                ME.has(Zone::Exile, BEARS, 2),
                stack(2),
                Resolve,
                ME.life(17),
                Resolve,
                ME.has(Zone::Hand, names::ISLAND, 2),
            ]),
    ];

/// A card gains harmonize, its cost the card's mana cost
/// ([CR 702.180a](https://yawgatog.com/resources/magic-rules/#R702180a)). The creature that gave
/// it is tapped, and its power of 3 takes the whole generic part. The spell is exiled.
pub const HARMONIZE: &[Scenario] = &[
    Scenario::new("Divination given harmonize costs {U} with Songcrafter Mage tapped")
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .graveyard(P0, &[DIVINATION])
        .hand(P0, &[SONGCRAFTER])
        .library(P0, &[names::ISLAND; 5])
        .actions(&[
            ME.casts(SONGCRAFTER),
            Resolve,
            Resolve,
            harmonizes(DIVINATION),
            ME.picks_up_to(SONGCRAFTER),
            ME.tapped(SONGCRAFTER, 1),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
            ME.has(Zone::Exile, DIVINATION, 1),
        ]),
    // Blaze is {X}{R}. X is announced as 4, and the 3-power Mage leaves {1}{R} to pay.
    Scenario::new("The X of a card given harmonize is announced and reduced")
        .interaction(&[names::BLAZE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                props::FLIER.card,
            ],
        )
        .graveyard(P0, &[names::BLAZE])
        .hand(P0, &[SONGCRAFTER])
        .actions(&[
            ME.casts(SONGCRAFTER),
            Resolve,
            Resolve,
            harmonizes(names::BLAZE),
            ME.x(4),
            ME.targets_player(THEM),
            ME.picks_up_to(SONGCRAFTER),
            ME.tapped(SONGCRAFTER, 1),
            Resolve,
            THEM.life(16),
            ME.has(Zone::Exile, names::BLAZE, 1),
        ]),
];

/// A card exiled with time counters gains suspend
/// ([CR 702.62a](https://yawgatog.com/resources/magic-rules/#R70262a)): the second spell of the
/// turn is copied and exiled, and four upkeeps later its owner casts it for nothing. The copy of
/// a creature spell is a token.
pub const SUSPEND: &[Scenario] = &[
    Scenario::new("Taigam copies the second spell and exiles it")
        .interaction(&[BOLT])
        .battlefield(P0, &[TAIGAM, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            stack(1),
            ME.has(Zone::Exile, BOLT, 1),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("The spell Taigam exiled is cast for nothing after four upkeeps")
        .interaction(&[BOLT])
        .battlefield(P0, &[TAIGAM, names::MOUNTAIN, names::FOREST, names::FOREST])
        .hand(P0, &[BOLT, BEARS])
        .library(P0, &[names::ISLAND; 10])
        .library(P1, &[names::ISLAND; 10])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, BEARS, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(7, TurnStep::Upkeep),
            Resolve,
            advance_to(7, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(9, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 2),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
];

/// "The next spell you cast this turn can't be countered"
/// ([CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a)): the first is not
/// countered, and the one after it is.
pub const PROTECTED: &[Scenario] =
    &[
        Scenario::new("Only the next spell after Mistrise Village's ability can't be countered")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[VILLAGE, names::ISLAND, names::MOUNTAIN, names::MOUNTAIN],
            )
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P1, &[names::ISLAND; 4])
            .hand(P1, &[COUNTER, COUNTER])
            .actions(&[
                ME.activates(VILLAGE, 2),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.passes(),
                THEM.casts(COUNTER),
                Resolve,
                stack(1),
                Resolve,
                THEM.life(17),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(COUNTER),
                stack(0),
                THEM.life(17),
            ]),
    ];

/// "You may cast any number of spells ... from among them"
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)): both cards are cast as the
/// ability resolves, the second above the first, or none is, and those stay exiled.
pub const ANY_NUMBER: &[Scenario] = &[
    Scenario::new("Kotis casts both cards it exiled, one after the other")
        .interaction(&[BOLT])
        .battlefield(P0, &[KOTIS])
        .library(P1, &[BEARS, BOLT, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.attacks_with(KOTIS),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("The cards Kotis's controller does not cast stay in exile")
        .interaction(&[BOLT])
        .battlefield(P0, &[KOTIS])
        .library(P1, &[BEARS, BOLT, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.attacks_with(KOTIS),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            Resolve,
            THEM.life(15),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
];
