// Generated from the card store by `just card header`: notes go below the end marker.
//! Marketwatch Phantom {1}{W}
//! Creature — Spirit Detective, 2/2
//!
//! Whenever another creature you control with power 2 or less enters, this creature gains flying
//! until end of turn.
// End of the generated card header.
// Provisional (unread efe133c88516, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::MarketwatchPhantom
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
