// Generated from the card store by `just card header`: notes go below the end marker.
//! Horror of the Broken Lands {4}{B}
//! Creature — Horror, 4/4
//!
//! Whenever you cycle or discard another card, this creature gets +2/+1 until end of turn.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 8e5b3e655ad7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorrorOfTheBrokenLands
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Discards,
                    vellum_card::Subject::Another(Filter::Any),
                )
                .whose(Players::You)
            },
        )
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{B}")),
    ])
    .card();
