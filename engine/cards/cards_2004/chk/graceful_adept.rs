// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Adept {2}{U}
//! Creature — Human Wizard, 1/3
//!
//! You have no maximum hand size.
// End of the generated card header.
// Provisional (unread e26109b1ec1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulAdept
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        when: When::AsUsual,
    })])
    .card();
