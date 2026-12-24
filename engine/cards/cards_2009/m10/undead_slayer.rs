// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Slayer {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! {W}, {T}: Exile target Skeleton, Vampire, or Zombie.
// End of the generated card header.
// Provisional (unread 84ad57bcdebc, rulings, ui): `just set debt` says what is left to settle.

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
