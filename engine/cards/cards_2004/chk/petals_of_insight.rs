// Generated from the card store by `just card header`: notes go below the end marker.
//! Petals of Insight {4}{U}
//! Sorcery — Arcane
//!
//! Look at the top three cards of your library. You may put those cards on the bottom of your
//! library in any order. If you do, return Petals of Insight to its owner's hand. Otherwise, draw
//! three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP_THREE: Objects = top_of_library(&Players::You, 3);

pub static CARD: CardDef = Printed::PetalsOfInsight
    .abilities(&[Ability::spell().effect(&sequence(&[
        look_at(you(), TOP_THREE),
        may(
            you(),
            &put_into_library(those(), LibraryPosition::BottomAnyOrder),
        ),
        if_else(if_you_do(), &return_to_hand(this()), &draw(you(), 3)),
    ]))])
    .card();
