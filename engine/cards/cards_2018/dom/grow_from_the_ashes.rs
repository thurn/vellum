// Generated from the card store by `just card header`: notes go below the end marker.
//! Grow from the Ashes {2}{G}
//! Sorcery
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Search your library for a basic land card, put it onto the battlefield, then shuffle. If this
//! spell was kicked, instead search your library for two basic land cards, put them onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC: Filter = Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]);

pub static CARD: CardDef = Printed::GrowFromTheAshes
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &Effect::Search {
            player: you(),
            filter: BASIC,
            count: Amount::Fixed(2),
            found: Found::OntoBattlefield,
        },
        &search(you(), BASIC, Found::OntoBattlefield),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
