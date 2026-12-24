// Generated from the card store by `just card header`: notes go below the end marker.
//! Atzocan Archer {2}{G}
//! Creature — Human Archer, 1/4
//!
//! Reach
//! When this creature enters, you may have it fight another target creature. (Each deals damage
//! equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 9d8ad0199d92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtzocanArcher
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&may(you(), &fight(this(), target())))])
    .card();
