// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Renewal {1}{W}
//! Enchantment
//!
//! Whenever a creature is put into your graveyard from the battlefield, you may sacrifice this
//! enchantment. If you do, return that card to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

/// "A creature is put into your graveyard": the graveyard is its owner's.
const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[creature(), Filter::Owned(&Players::You)])),
);

pub static CARD: CardDef = Printed::AngelicRenewal
    .abilities(&[Ability::triggered(&YOURS_DIES).effect(&sequence(&[
        may(you(), &sacrifice(this())),
        if_then(
            Condition::Did,
            &return_to_battlefield(that_card_from_your_graveyard()),
        ),
    ]))])
    .card();
