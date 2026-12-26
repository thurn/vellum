// Generated from the card store by `just card header`: notes go below the end marker.
//! Teardrop Kami {U}
//! Creature — Spirit, 1/1
//!
//! Sacrifice this creature: You may tap or untap target creature.
// End of the generated card header.
// Provisional (unread 3d8d8db4b1d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeardropKami
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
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
