// Generated from the card store by `just card header`: notes go below the end marker.
//! Hope Tender {1}{G}
//! Creature — Human Druid, 2/2
//!
//! {1}, {T}: Untap target land.
//! {1}, {T}, Exert this creature: Untap two target lands. (An exerted creature won't untap during
//! your next untap step.)
// End of the generated card header.
// Provisional (unread 44b8ee4c234c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HopeTender
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::EXERT]))
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
