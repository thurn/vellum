// Generated from the card store by `just card header`: notes go below the end marker.
//! The Five Doctors {5}{G}
//! Sorcery
//!
//! Kicker {5} (You may pay an additional {5} as you cast this spell.)
//! Search your library and/or graveyard for up to five Doctor cards, reveal them, and put them into
//! your hand. If you search your library this way, shuffle. If this spell was kicked, put those
//! cards onto the battlefield instead of putting them into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOCTOR: Filter = Filter::Subtype(Subtype::Doctor);

pub static CARD: CardDef = Printed::TheFiveDoctors
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &search_either(DOCTOR, 5, Found::OntoBattlefield),
        &search_either(DOCTOR, 5, Found::RevealToHand),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
