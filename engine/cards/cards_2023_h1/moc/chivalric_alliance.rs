// Generated from the card store by `just card header`: notes go below the end marker.
//! Chivalric Alliance {1}{W}
//! Enchantment
//!
//! Whenever you attack with two or more creatures, draw a card.
//! {2}, Discard a card: Create a 2/2 white and blue Knight creature token with vigilance.
// End of the generated card header.
// Provisional (unread 4cf169784c5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chivalric Alliance
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::ChivalricAlliance
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(2),
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::discard(Filter::Any)]))
            .effect(&create_tokens(you(), &KNIGHT, 1)),
    ])
    .card()
    .creating(&[&KNIGHT]);
