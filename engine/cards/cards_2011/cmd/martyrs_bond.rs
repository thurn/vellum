// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr's Bond {4}{W}{W}
//! Enchantment
//!
//! Whenever this enchantment or another nonland permanent you control is put into a graveyard from
//! the battlefield, each opponent sacrifices a permanent of their choice that shares a card type
//! with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "This enchantment or another nonland permanent you control".
const NONLAND_LOST: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MartyrsBond
    .abilities(
        &[Ability::triggered(&NONLAND_LOST).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::SharesCardTypeWith(&Objects::TriggeredOn),
            1,
        ))],
    )
    .card();
