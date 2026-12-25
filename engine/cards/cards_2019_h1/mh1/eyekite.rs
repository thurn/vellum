// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyekite {1}{U}
//! Creature — Drake, 1/2
//!
//! Flying
//! This creature gets +2/+0 as long as you've drawn two or more cards this turn.
// End of the generated card header.
// Provisional (unread 3654b18eb030, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eyekite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
