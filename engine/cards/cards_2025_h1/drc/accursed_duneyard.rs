// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Duneyard
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Regenerate target Shade, Skeleton, Specter, Spirit, Vampire, Wraith, or Zombie. (The
//! next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all
//! damage on it.)
// End of the generated card header.
// Phase draft c68e718b9c25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccursedDuneyard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Shade),
                    Filter::Subtype(Subtype::Skeleton),
                    Filter::Subtype(Subtype::Specter),
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Subtype(Subtype::Wraith),
                    Filter::Subtype(Subtype::Zombie),
                ]),
            ))
            .effect(&regenerate(target())),
    ])
    .card();
