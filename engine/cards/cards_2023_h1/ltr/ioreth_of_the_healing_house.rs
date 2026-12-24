// Generated from the card store by `just card header`: notes go below the end marker.
//! Ioreth of the Healing House {2}{U}
//! Legendary Creature — Human Cleric, 1/4
//!
//! {T}: Untap another target permanent.
//! {T}: Untap two other target legendary creatures.
// End of the generated card header.
// Provisional (unread e0862ac7d90c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IorethOfTheHealingHouse
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::TAP)
            .target(
                &TargetSpec::exactly(
                    2,
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                )
                .other(),
            )
            .effect(&Effect::Untap(target())),
    ])
    .card();
