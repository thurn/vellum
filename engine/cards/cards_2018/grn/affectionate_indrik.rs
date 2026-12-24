// Generated from the card store by `just card header`: notes go below the end marker.
//! Affectionate Indrik {5}{G}
//! Creature — Beast, 4/4
//!
//! When this creature enters, you may have it fight target creature you don't control. (Each deals
//! damage equal to its power to the other.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AffectionateIndrik
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&yours())]),
        ))
        .effect(&may(you(), &fight(this(), target())))])
    .card();
