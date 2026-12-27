//! Boards for prowl, a cost that may be paid after a creature that shares a creature type with the
//! card has dealt a player combat damage.

use vellum_card_names::names::{COUNTERSPELL, GRENZOS_CUTTHROAT, ISLAND, LATCHKEY_FAERIE};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::prelude::advance_to;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};

use super::shorthand::{LANDS, choose};

/// The human has a Goblin Rogue on the battlefield, a Faerie Rogue with prowl in hand, and
/// `lands` to cast it with. The opponent has nothing to block with.
const fn prowl(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    const ROGUE: &[Permanent] = &[Permanent::new(GRENZOS_CUTTHROAT)];
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[LATCHKEY_FAERIE])
        .permanents(P0, ROGUE)
        .battlefield(P0, lands)
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// The Rogue deals combat damage, and the second main phase begins.
const ROGUE_CONNECTS: &[Action] = &[
    choose(P0, DecisionKind::Attacker, GRENZOS_CUTTHROAT),
    advance_to(3, TurnStep::PostcombatMain),
];

/// Boards for prowl.
pub(super) const PROWL: &[Scenario] = &[
    // Latchkey Faerie costs {3}{U}, or {2}{U} for its prowl cost. Both can be paid.
    prowl("prowl", &[ISLAND; 4]).actions(ROGUE_CONNECTS),
    // The same Rogue has not attacked, so the card can be cast only for its mana cost.
    prowl("prowl-unmet", &[ISLAND; 4]),
];
