// Generated from the card store by `just card header`: notes go below the end marker.
//! Jake Sisko, War Correspondent {1}{G}
//! Legendary Creature — Human Citizen, 2/2
//!
//! Landfall — Whenever a land you control enters, you gain 1 life. If this is the second time this
//! ability has resolved this turn, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 05e998db9c13, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JakeSiskoWarCorrespondent
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            gain_life(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(2),
                ),
                &investigate(),
            ),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
