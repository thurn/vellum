// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarled Sage {3}{G}{G}
//! Creature — Treefolk Druid, 4/4
//!
//! Reach (This creature can block creatures with flying.)
//! As long as you've drawn two or more cards this turn, this creature gets +0/+2 and has vigilance.
//! (Attacking doesn't cause it to tap.)
// End of the generated card header.
// Provisional (unread bad5c75cf033, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarledSage
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[
            Modification::ModifyPt(0, 2),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
