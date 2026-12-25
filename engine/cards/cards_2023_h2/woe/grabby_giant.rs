// Generated from the card store by `just card header`: notes go below the end marker.
//! Grabby Giant {3}{R}
//! Creature — Giant, 4/3
//!
//! Reach
//! {2}{R}, Sacrifice an artifact or land: Draw a card.
//!
//! That's Mine {1}{R}
//! Instant — Adventure
//!
//! Create a Treasure token. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 40424b5c5377, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = card_with_shape(
    Card::GrabbyGiant,
    PrintedShape::GrabbyGiant,
    &[
        Printed::GrabbyGiant
            .keywords(Keywords::REACH)
            .abilities(&[Ability::activated(Cost::of(
                mana("{2}{R}"),
                &[CostPart::sacrifice(Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::LAND),
                ]))],
            ))
            .effect(&draw(you(), 1))]),
        Printed::ThatsMine.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        ))]),
    ],
)
.creating(&[&TREASURE]);
