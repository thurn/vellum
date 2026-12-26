// Generated from the card store by `just card header`: notes go below the end marker.
//! Saproling Migration {1}{G}
//! Sorcery
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Create two 1/1 green Saproling creature tokens. If this spell was kicked, create four of those
//! tokens instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saproling Migration
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SaprolingMigration
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &create_tokens(you(), &SAPROLING, 4),
        &create_tokens(you(), &SAPROLING, 2),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
