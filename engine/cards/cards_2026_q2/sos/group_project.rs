// Generated from the card store by `just card header`: notes go below the end marker.
//! Group Project {1}{W}
//! Sorcery
//!
//! Create a 2/2 red and white Spirit creature token.
//! Flashback—Tap three untapped creatures you control. (You may cast this card from your graveyard
//! for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Group Project
static SPIRIT: CardDef = Token::SpiritTokenWr22.card();

pub static CARD: CardDef = Printed::GroupProject
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SPIRIT, 1))])
    .casting(&[CastingOption::Flashback {
        cost: ManaCost::NONE,
        parts: &[CostPart::tap_n(creature(), 3)],
    }])
    .card()
    .creating(&[&SPIRIT]);
