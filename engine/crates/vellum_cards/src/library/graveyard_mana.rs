//! Mana abilities whose cost exiles a card from its controller's graveyard, as Molt Tender's "{T},
//! Exile a card from your graveyard: Add one mana of any color." does. Each activation takes a
//! card of its own ([CR 118.3]): "A player can't pay a cost without having the necessary resources
//! to pay it fully."
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::{names, props};

const TENDER: &str = names::MOLT_TENDER;
/// {1}{G}.
const CREATURE: &str = props::GREEN_CREATURE.card;

/// Whether player 0 can cast the creature from their hand.
const fn can_cast(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: CREATURE,
        available,
    })
}

/// Player 0 holds the creature.
const HOLDING: Scenario = Scenario::new("")
    .at(1, P0, TurnStep::PrecombatMain)
    .hand(P0, &[CREATURE]);

const TENDERS: &[Scenario] = &[
    HOLDING
        .titled("Molt Tender exiles the card its controller chooses for one mana")
        // Something for one red mana to pay for, so that player 0 keeps priority.
        .hand(P0, &[props::EQUIPMENT.card])
        .battlefield(P0, &[TENDER])
        .graveyard(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.activates(TENDER, 1),
            ME.picks(names::ISLAND),
            ME.chooses_color(Colors::RED),
            stack(0),
            ME.mana(ManaColor::Red, 1),
            ME.tapped(TENDER, 1),
            ME.has(Zone::Exile, names::ISLAND, 1),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
        ]),
    HOLDING
        .titled("Molt Tender's mana pays for a spell")
        .battlefield(P0, &[TENDER, names::MOUNTAIN])
        .graveyard(P0, &[names::PLAINS])
        .actions(&[
            can_cast(true),
            ME.casts(CREATURE),
            Resolve,
            ME.controls(CREATURE, 1),
            ME.has(Zone::Exile, names::PLAINS, 1),
            ME.tapped(TENDER, 1),
        ]),
    HOLDING
        .titled("Molt Tender adds no mana with an empty graveyard")
        .battlefield(P0, &[TENDER, names::MOUNTAIN])
        .actions(&[can_cast(false)]),
    HOLDING
        .titled("two cards in the graveyard pay for two Molt Tenders")
        .battlefield(P0, &[TENDER, TENDER])
        .graveyard(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            can_cast(true),
            ME.casts(CREATURE),
            ME.chooses(DecisionKind::PaymentPlan, TENDER),
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::RED),
            Resolve,
            ME.controls(CREATURE, 1),
            ME.has(Zone::Exile, names::PLAINS, 2),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(TENDER, TENDERS)];
