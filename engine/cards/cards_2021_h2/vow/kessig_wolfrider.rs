// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Wolfrider {R}
//! Creature — Human Knight, 1/2
//!
//! Menace
//! {2}{R}, {T}, Exile three cards from your graveyard: Create a 3/2 red Wolf creature token.
// End of the generated card header.
// Provisional (unread 1ff104a85c66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kessig Wolfrider
static WOLF: CardDef = Token::WolfTokenR.card();

pub static CARD: CardDef = Printed::KessigWolfrider
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[
            CostPart::TAP,
            CostPart::exile(3, Zone::Graveyard, Filter::Any),
        ],
    ))
    .effect(&create_tokens(you(), &WOLF, 1))])
    .card()
    .creating(&[&WOLF]);
