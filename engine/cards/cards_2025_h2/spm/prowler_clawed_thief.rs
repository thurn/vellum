// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowler, Clawed Thief {1}{U}{B}
//! Legendary Creature — Human Rogue Villain, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever another Villain you control enters, Prowler connives. (Draw a card, then discard a
//! card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ProwlerClawedThief
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&connives(this()))])
    .card();
