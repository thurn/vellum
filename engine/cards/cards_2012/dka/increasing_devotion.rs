// Generated from the card store by `just card header`: notes go below the end marker.
//! Increasing Devotion {3}{W}{W}
//! Sorcery
//!
//! Create five 1/1 white Human creature tokens. If this spell was cast from a graveyard, create ten
//! of those tokens instead.
//! Flashback {7}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Increasing Devotion
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::IncreasingDevotion
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &create_tokens(you(), &HUMAN, 10),
        &create_tokens(you(), &HUMAN, 5),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Token))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{W}{W}"),
        parts: &[],
    }])
    .card()
    .creating(&[&HUMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
