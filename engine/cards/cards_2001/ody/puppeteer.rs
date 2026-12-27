// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppeteer {2}{U}
//! Creature — Human Wizard, 1/2
//!
//! {U}, {T}: You may tap or untap target creature.
// End of the generated card header.
// Provisional (unread b6a3e17f5fe7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Puppeteer
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            ))],
    )
    .card();
