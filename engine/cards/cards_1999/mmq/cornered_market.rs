// Generated from the card store by `just card header`: notes go below the end marker.
//! Cornered Market {2}{W}
//! Enchantment
//!
//! Players can't cast spells with the same name as a nontoken permanent.
//! Players can't play nonbasic lands with the same name as a nontoken permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorneredMarket
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastNamed(Named::OfPermanent(&nontoken())),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayLandsNamed(Named::NonbasicOfPermanent(&nontoken())),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
