// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Acolyte {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, draw a card.
//!
//! Mend the Wilds {G}
//! Instant — Adventure
//!
//! Put target permanent card from your graveyard on top of your library. (Then exile this card. You
//! may cast the creature later from exile.)
// End of the generated card header.
// Phase draft 1970bfb8b3be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WoodlandAcolyte,
    PrintedShape::WoodlandAcolyte,
    &[
        Printed::WoodlandAcolyte.abilities(&[when_enters(&draw(you(), 1))]),
        Printed::MendTheWilds.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top))]),
    ],
);
