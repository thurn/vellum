// Generated from the card store by `just card header`: notes go below the end marker.
//! Pus Kami {5}{B}{B}
//! Creature — Spirit, 3/3
//!
//! {B}, Sacrifice this creature: Destroy target nonblack creature.
//! Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread ad3a66f578d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PusKami
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::soulshift(6),
    ])
    .card();
