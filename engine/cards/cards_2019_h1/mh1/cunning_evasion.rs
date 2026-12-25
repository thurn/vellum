// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Evasion {1}{U}
//! Enchantment
//!
//! Whenever a creature you control becomes blocked, you may return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 977f461b00df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CunningEvasion
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &return_to_hand(that_card())))])
    .card();
