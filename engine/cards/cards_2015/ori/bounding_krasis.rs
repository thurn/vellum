// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounding Krasis {1}{G}{U}
//! Creature — Fish Lizard, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, you may tap or untap target creature.
// End of the generated card header.
// Provisional (unread a41fb4187bb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoundingKrasis
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))])
    .card();
