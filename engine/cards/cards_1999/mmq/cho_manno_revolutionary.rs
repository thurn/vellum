// Generated from the card store by `just card header`: notes go below the end marker.
//! Cho-Manno, Revolutionary {2}{W}{W}
//! Legendary Creature — Human Rebel, 2/2
//!
//! Prevent all damage that would be dealt to Cho-Manno.
// End of the generated card header.
// Provisional (unread 4504e906e56d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ChoMannoRevolutionary
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
