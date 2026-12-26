// Generated from the card store by `just card header`: notes go below the end marker.
//! Mascot Exhibition {7}
//! Sorcery — Lesson
//!
//! Create a 2/1 white and black Inkling creature token with flying, a 3/2 red and white Spirit
//! creature token, and a 4/4 blue and red Elemental creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mascot Exhibition
static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();
static SPIRIT: CardDef = Token::SpiritTokenWr.card();
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::MascotExhibition
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &INKLING, 1),
        create_tokens(you(), &SPIRIT, 1),
        create_tokens(you(), &ELEMENTAL, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared, Join::AndShared])])
    .card()
    .creating(&[&INKLING, &SPIRIT, &ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
