// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet Strings {3}
//! Artifact
//!
//! {2}, {T}: You may tap or untap target creature.
// End of the generated card header.
// Provisional (unread 43f10cc02442, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuppetStrings
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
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
