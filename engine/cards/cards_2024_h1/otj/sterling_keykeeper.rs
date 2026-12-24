// Generated from the card store by `just card header`: notes go below the end marker.
//! Sterling Keykeeper {1}{W}
//! Creature — Human Mercenary, 2/2
//!
//! {2}, {T}: Tap target non-Mount creature.
// End of the generated card header.
// Provisional (unread 451263838e33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SterlingKeykeeper
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Mount)),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
