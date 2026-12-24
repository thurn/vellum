// Generated from the card store by `just card header`: notes go below the end marker.
//! Lonesome Unicorn {4}{W}
//! Creature — Unicorn, 3/3
//!
//! Vigilance
//!
//! Rider in Need {2}{W}
//! Sorcery — Adventure
//!
//! Create a 2/2 white Knight creature token with vigilance. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Provisional (unread a917dcc55904, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lonesome Unicorn // Rider in Need
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = card_with_shape(
    Card::LonesomeUnicorn,
    PrintedShape::LonesomeUnicorn,
    &[
        Printed::LonesomeUnicorn.keywords(Keywords::VIGILANCE),
        Printed::RiderInNeed.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &KNIGHT,
            1,
        ))]),
    ],
)
.creating(&[&KNIGHT]);
