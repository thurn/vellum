//! A spell with assist among four players: the caster chooses who helps, the player chosen says how
//! much they pay, and the other two look on (CR 702.132a).

use vellum_card_names::names::{COUNTERSPELL, GAME_PLAN, ISLAND, PLAINS};
use vellum_engine::{DecisionKind, Seat, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, P3, Pick, Scenario};

use super::shorthand::LANDS;

/// The caster could pay alone, so they may also ask nobody, or be paid nothing.
const CHOOSE: Scenario = Scenario::new("assist-four-choose")
    .seats(4)
    .at(5, P0, TurnStep::PostcombatMain)
    .hand(P0, &[GAME_PLAN])
    .battlefield(P0, &[ISLAND; 6])
    .library(P0, LANDS)
    .battlefield(P1, &[ISLAND; 2])
    .library(P1, LANDS)
    .battlefield(P2, &[ISLAND; 4])
    .library(P2, LANDS)
    .battlefield(P3, &[ISLAND; 3])
    .library(P3, LANDS);

/// The third player casts the spell and needs three of another's mana. The first, whose app it is,
/// has two kinds of land, so that which of them they tap is a choice, and an answer to the spell.
const ASK: Scenario = Scenario::new("assist-four-help")
    .seats(4)
    .at(7, P2, TurnStep::PostcombatMain)
    .hand(P0, &[COUNTERSPELL])
    .battlefield(P0, &[ISLAND, ISLAND, PLAINS, PLAINS])
    .library(P0, LANDS)
    .battlefield(P1, &[ISLAND; 2])
    .library(P1, LANDS)
    .hand(P2, &[GAME_PLAN])
    .battlefield(P2, &[ISLAND; 3])
    .library(P2, LANDS)
    .battlefield(P3, &[ISLAND; 3])
    .library(P3, LANDS);

const fn asks(player: Seat) -> Action {
    Action::answer(P2, DecisionKind::ChooseObject, Pick::Player { player })
}

const fn pays(player: Seat, n: u64) -> Action {
    Action::answer(player, DecisionKind::Mode, Pick::Number { n })
}

pub(super) const ASSIST: &[Scenario] = &[
    CHOOSE,
    ASK.actions(&[Action::cast(P2, GAME_PLAN), asks(P0)]),
    // The first player looks on as the last pays.
    ASK.titled("assist-four-watch")
        .actions(&[Action::cast(P2, GAME_PLAN), asks(P3), pays(P3, 3)]),
    // Two is too little, so the card goes back to the caster's hand.
    ASK.titled("assist-four-undone")
        .actions(&[Action::cast(P2, GAME_PLAN), asks(P3), pays(P3, 2)]),
];
