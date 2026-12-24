// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Riftcutter {4}{R}
//! Creature — Human Barbarian, 3/3
//!
//! {R}, Sacrifice this creature: Destroy target land.
// End of the generated card header.
// Provisional (unread 99ebb1ea47df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianRiftcutter
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
    ])
    .card();
