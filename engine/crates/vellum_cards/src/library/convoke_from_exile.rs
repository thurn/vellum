//! Convoke that a permanent gives to spells cast from exile, alone and beside a cost that takes a
//! permanent ([CR 702.51a]): "For each colored mana in this spell's total cost, you may tap an
//! untapped creature of that color you control rather than pay that mana."
//!
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const THRASHER: &str = names::PARTY_THRASHER;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "As an additional cost to cast this spell, sacrifice a creature."
const RITES: &str = names::VILLAGE_RITES;
/// "As an additional cost to cast this spell, sacrifice a land."
const ROTATION: &str = names::CROP_ROTATION;
/// A black creature with no mana ability.
const RATS: &str = names::BOG_RATS;
const CREATURE: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;

/// "Noncreature spells you cast from exile have convoke."
const CONVOKE_FROM_EXILE: &[Scenario] = &[
    // The Thrasher is red, so tapping it pays for {R}.
    Scenario::new("Party Thrasher gives a noncreature spell cast from exile convoke")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[THRASHER])
        .hand(P0, &[ISLAND])
        .library(P0, &[ISLAND, BOLT, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.picks(BOLT),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(THRASHER, 1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Party Thrasher gives a spell cast from the hand no convoke")
        .interaction(&[BOLT])
        .battlefield(P0, &[THRASHER])
        .hand(P0, &[BOLT, ISLAND])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// Whether player 0 can cast `card` from exile.
const fn can_cast(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card,
        available,
    })
}

/// Player 0 discards a card for Party Thrasher in their next turn, and controls no land.
const DISCARDS: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::End)
    .hand(P0, &[ISLAND]);

/// Village Rites is one of the cards exiled, and player 0 controls a black creature for its {B}.
const EXILES_RITES: Scenario = DISCARDS
    .interaction(&[RITES, RATS])
    .battlefield(P0, &[THRASHER, RATS, CREATURE])
    .library(P0, &[ISLAND, RITES, ISLAND, ISLAND, ISLAND]);

/// A spell that convoke alone can pay for, and that also takes a permanent as a cost. A creature
/// tapped for convoke can still be sacrificed.
const CONVOKE_BESIDE_A_SACRIFICE: &[Scenario] = &[
    EXILES_RITES
        .titled("A creature convokes Village Rites cast from exile and is then sacrificed")
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.picks(RITES),
            ME.casts(RITES),
            ME.picks(RATS),
            ME.has(Zone::Graveyard, RATS, 1),
            ME.tapped(THRASHER, 0),
            ME.tapped(CREATURE, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 3),
        ]),
    EXILES_RITES
        .titled("A creature convokes Village Rites cast from exile and another is sacrificed")
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.picks(RITES),
            ME.casts(RITES),
            ME.picks(CREATURE),
            ME.has(Zone::Graveyard, CREATURE, 1),
            ME.tapped(RATS, 1),
            ME.tapped(THRASHER, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 3),
        ]),
    DISCARDS
        .titled("Village Rites can't be cast where no black creature can convoke it")
        .interaction(&[RITES])
        .battlefield(P0, &[THRASHER, CREATURE])
        .library(P0, &[ISLAND, RITES, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.picks(RITES),
            can_cast(RITES, false),
        ]),
    // The green creature could pay {G}.
    DISCARDS
        .titled("Crop Rotation can't be cast where convoke could pay but no land can be sacrificed")
        .interaction(&[ROTATION])
        .battlefield(P0, &[THRASHER, CREATURE])
        .library(P0, &[ISLAND, ROTATION, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.picks(ROTATION),
            can_cast(ROTATION, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (THRASHER, CONVOKE_FROM_EXILE),
    (THRASHER, CONVOKE_BESIDE_A_SACRIFICE),
];
