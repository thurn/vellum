// Generated from the card store by `just card header`: notes go below the end marker.
//! Sram's Expertise {2}{W}{W}
//! Sorcery
//!
//! Create three 1/1 colorless Servo artifact creature tokens.
//! You may cast a spell with mana value 3 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (unread 5bc3b56fe70d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sram's Expertise
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::SramsExpertise
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SERVO, 3),
        may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(3))),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SERVO]);
