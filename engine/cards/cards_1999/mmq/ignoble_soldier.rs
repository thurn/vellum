// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignoble Soldier {2}{W}
//! Creature — Human Soldier, 3/1
//!
//! Whenever this creature becomes blocked, prevent all combat damage that would be dealt by it this
//! turn.
// End of the generated card header.
// Provisional (unread 81d6a849dc28, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgnobleSoldier
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&prevent_damage(
            Recipients::Permanents(this()),
            Prevention::All,
            None,
            PreventSide::By,
            true,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
