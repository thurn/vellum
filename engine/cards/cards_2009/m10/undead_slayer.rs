// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Slayer {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! {W}, {T}: Exile target Skeleton, Vampire, or Zombie.
// End of the generated card header.
// Phase draft 84ad57bcdebc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndeadSlayer
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Skeleton),
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Subtype(Subtype::Zombie),
                ]),
            ))
            .effect(&exile(target()))],
    )
    .card();
