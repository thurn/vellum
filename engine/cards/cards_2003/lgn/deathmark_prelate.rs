// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathmark Prelate {3}{B}
//! Creature — Human Cleric, 2/3
//!
//! {2}{B}, {T}, Sacrifice a Zombie: Destroy target non-Zombie creature. It can't be regenerated.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 519858cbaa17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathmarkPrelate
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Zombie)),
        ],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Zombie)),
        ]),
    ))
    .effect(&destroy_without_regeneration(target()))])
    .card();
