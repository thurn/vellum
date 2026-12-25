// Generated from the card store by `just card header`: notes go below the end marker.
//! Sly Requisitioner {4}{B}
//! Creature — Human Artificer, 2/2
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a
//! 1/1 colorless Servo artifact creature token.
// End of the generated card header.
// Provisional (unread 54b72e3b7dbe, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sly Requisitioner
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::SlyRequisitioner
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SERVO, 1))])
    .card()
    .creating(&[&SERVO]);
