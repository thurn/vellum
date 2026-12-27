// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonybrook Angler {1}{U}
//! Creature — Merfolk Wizard, 1/2
//!
//! {1}{U}, {T}: You may tap or untap target creature.
// End of the generated card header.
// Provisional (unread 965422560f3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonybrookAngler
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
    ])
    .card();
