// Generated from the card store by `just card header`: notes go below the end marker.
//! Ovalchase Daredevil {3}{B}
//! Creature — Human Pilot, 4/2
//!
//! Whenever an artifact you control enters, you may return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 5fbf37763ebb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OvalchaseDaredevil
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .in_graveyard()
        .effect(&may(you(), &return_to_hand(this())))])
    .card();
