// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambrosia Whiteheart {1}{W}
//! Legendary Creature — Bird, 2/2
//!
//! Flash
//! When Ambrosia Whiteheart enters, you may return another permanent you control to its owner's
//! hand.
//! Landfall — Whenever a land you control enters, Ambrosia Whiteheart gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbrosiaWhiteheart
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                Objects::Other(&permanents_controlled_by(&you(), Filter::Any)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
