// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Hydromancer {2}{G}
//! Creature — Elf Wizard, 3/2
//!
//! Kicker {3}{U} (You may pay an additional {3}{U} as you cast this spell.)
//! When this creature enters, if it was kicked, create a token that's a copy of target creature you
//! control.
// End of the generated card header.
// Provisional (unread 84bec652cb64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHydromancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
