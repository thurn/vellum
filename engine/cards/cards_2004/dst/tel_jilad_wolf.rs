// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Wolf {2}{G}
//! Creature — Wolf, 2/2
//!
//! Whenever this creature becomes blocked by an artifact creature, this creature gets +3/+3 until
//! end of turn.
// End of the generated card header.
// Provisional (unread 72744f8bd64b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_blocked_by(
    &const {
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ])
    },
);

pub static CARD: CardDef = Printed::TelJiladWolf
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
