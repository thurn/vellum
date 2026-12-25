// Generated from the card store by `just card header`: notes go below the end marker.
//! Trench Stalker {4}{B}
//! Creature — Beast Horror, 4/5
//!
//! As long as you've drawn two or more cards this turn, this creature has deathtouch and lifelink.
// End of the generated card header.
// Provisional (unread f76f8ae85fdd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrenchStalker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::AddKeywords(
            Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        )],
    })])
    .card();
