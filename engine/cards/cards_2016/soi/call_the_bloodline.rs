// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Bloodline {1}{B}
//! Enchantment
//!
//! {1}, Discard a card: Create a 1/1 black Vampire Knight creature token with lifelink. Activate
//! only once each turn.
// End of the generated card header.
// Provisional (unread fa494743753e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Call the Bloodline
static VAMPIRE_KNIGHT: CardDef = Token::VampireKnightToken
    .keywords(Keywords::LIFELINK)
    .card();

pub static CARD: CardDef = Printed::CallTheBloodline
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]))
            .once_each_turn()
            .effect(&create_tokens(you(), &VAMPIRE_KNIGHT, 1)),
    ])
    .card()
    .creating(&[&VAMPIRE_KNIGHT]);
