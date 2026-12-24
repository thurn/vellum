// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Hunter {4}{R}
//! Creature — Giant, 5/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//!
//! Twice the Rage {1}{R}
//! Instant — Adventure
//!
//! Target creature gains double strike until end of turn. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Provisional (unread 099d4439dc55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwoHeadedHunter,
    PrintedShape::TwoHeadedHunter,
    &[
        Printed::TwoHeadedHunter.keywords(Keywords::MENACE),
        Printed::TwiceTheRage.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ))]),
    ],
);
