// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Commerce {1}{U}
//! Kindred Enchantment — Merfolk
//!
//! At the beginning of your end step, untap all Merfolk you control.
// End of the generated card header.
// Provisional (unread b2c0252d64fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowCommerce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
