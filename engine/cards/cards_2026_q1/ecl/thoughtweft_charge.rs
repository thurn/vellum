// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtweft Charge {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn. If a creature entered the battlefield under your
//! control this turn, draw a card.
// End of the generated card header.
// Provisional (unread c9b81cc592ef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtweftCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
