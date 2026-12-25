// Generated from the card store by `just card header`: notes go below the end marker.
//! Evangel of Synthesis {U}{B}
//! Creature — Phyrexian Human Cleric, 2/3
//!
//! When this creature enters, draw a card, then discard a card.
//! As long as you've drawn two or more cards this turn, this creature gets +1/+0 and has menace.
// End of the generated card header.
// Provisional (unread 6cdbe99cce20, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvangelOfSynthesis
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
