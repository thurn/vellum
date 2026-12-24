// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptive Student {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread 447ce67fa14b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptiveStudent
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
