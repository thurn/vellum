// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigardian Priest {1}{W}
//! Creature — Human Cleric, 1/2
//!
//! {1}, {T}: Tap target non-Human creature.
// End of the generated card header.
// Provisional (unread e1ad74beee94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardianPriest
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
