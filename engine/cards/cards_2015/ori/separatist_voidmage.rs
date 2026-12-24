// Generated from the card store by `just card header`: notes go below the end marker.
//! Separatist Voidmage {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 5bb1fecf4473, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeparatistVoidmage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
