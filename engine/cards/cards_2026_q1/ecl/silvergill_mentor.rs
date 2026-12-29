// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvergill Mentor {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! As an additional cost to cast this spell, behold a Merfolk or pay {2}. (To behold a Merfolk,
//! choose a Merfolk you control or reveal a Merfolk card from your hand.)
//! When this creature enters, create a 1/1 white and blue Merfolk creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Silvergill Mentor
static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::SilvergillMentor
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Merfolk))]),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[when_enters(&create_tokens(you(), &MERFOLK, 1))])
    .card()
    .creating(&[&MERFOLK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
