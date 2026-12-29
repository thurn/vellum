//! Casualty that a permanent gives its controller's spells: a creature with enough power sacrificed
//! for each instance paid for, one copy for each, and no copy without a payment ([CR 601.2b],
//! [CR 702.153a], [CR 702.153b]).
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 702.153a]: https://yawgatog.com/resources/magic-rules/#R702153a
//! [CR 702.153b]: https://yawgatog.com/resources/magic-rules/#R702153b

use vellum_card::{Castings, FaceIx, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const SILVERQUILL: &str = names::SILVERQUILL_THE_DISPUTANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const BLAZE: &str = names::BLAZE;
const GIANT: &str = names::BONECRUSHER_GIANT;
const CHAT: &str = names::A_LITTLE_CHAT;
const SENTRY: &str = names::SNUBHORN_SENTRY;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELK: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// `P0` casts `card` paying for `costs`.
const fn casts_with(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

const SCENARIOS: &[Scenario] = &[
    Scenario::new("a given casualty copies the spell, and the copy may have a new target")
        .interaction(&[BOLT])
        .battlefield(P0, &[SILVERQUILL, ELK, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .actions(&[
            casts_with(BOLT, Castings::only(0)),
            ME.targets_player(THEM),
            ME.picks(ELK),
            ME.has(Zone::Graveyard, ELK, 1),
            stack(2),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.life(20),
            Resolve,
            stack(0),
            THEM.life(17),
        ]),
    // A Little Chat prints casualty 1, and Silverquill gives it another. Each takes a creature.
    Scenario::new("a printed and a given casualty are paid for separately and copy twice")
        .interaction(&[CHAT])
        .battlefield(P0, &[SILVERQUILL, ELK, BEARS, ISLAND, ISLAND])
        .hand(P0, &[CHAT])
        .library(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::FOREST,
                MOUNTAIN,
                ISLAND,
                names::SWAMP,
            ],
        )
        .actions(&[
            casts_with(CHAT, Castings::only(0).with(1)),
            ME.picks(ELK),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, ELK, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SILVERQUILL, 1),
            ME.chooses(DecisionKind::TriggerOrder, CHAT),
            // The spell and its two copies each put a card into the hand.
            ME.picks(names::PLAINS),
            ME.picks(names::FOREST),
            ME.picks(ISLAND),
            stack(0),
            ME.has_cards(Zone::Hand, 3),
        ]),
    // Silverquill has power 4, so it is the only creature that could be sacrificed.
    Scenario::new("a creature with power 0 can't be sacrificed for a given casualty")
        .interaction(&[BOLT, SENTRY])
        .battlefield(P0, &[SILVERQUILL, SENTRY, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            casts_with(BOLT, Castings::only(0)),
            ME.targets_player(THEM),
            ME.controls(SENTRY, 1),
            ME.controls(SILVERQUILL, 0),
        ]),
    Scenario::new("a creature spell is given no casualty")
        .battlefield(P0, &[SILVERQUILL, ELK, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
            ME.controls(ELK, 1),
        ]),
    // The copy has the X that was announced for the spell (CR 707.10).
    Scenario::new("the copy a given casualty makes of an X spell has the same X")
        .interaction(&[BLAZE])
        .battlefield(P0, &[SILVERQUILL, ELK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .actions(&[
            casts_with(BLAZE, Castings::only(0)),
            ME.x(2),
            ME.targets_player(THEM),
            ME.picks(ELK),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            Resolve,
            stack(0),
            THEM.life(16),
        ]),
    // Stomp is an instant spell, though its card is a creature card in every zone but the stack.
    Scenario::new("an Adventure cast as an instant is given casualty")
        .interaction(&[GIANT])
        .battlefield(P0, &[SILVERQUILL, ELK, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            Action::Cast {
                player: P0,
                card: GIANT,
                face: FaceIx::BACK,
                costs: Castings::only(0),
            },
            ME.targets_player(THEM),
            ME.picks(ELK),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            Resolve,
            stack(0),
            THEM.life(16),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[(SILVERQUILL, SCENARIOS)];
