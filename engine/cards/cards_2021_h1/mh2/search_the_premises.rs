// Generated from the card store by `just card header`: notes go below the end marker.
//! Search the Premises {3}{W}
//! Enchantment
//!
//! Whenever a creature attacks you or a planeswalker you control, investigate. (Create a Clue
//! token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::SearchThePremises
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
