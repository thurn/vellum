// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Aethermage {1}{W}{U}
//! Creature — Human Wizard, 1/1
//!
//! Whenever a permanent is returned to your hand, you may pay {1}. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusAethermage
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::ReturnedToHand,
        vellum_card::Subject::A(Filter::Owned(&Players::You)),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
