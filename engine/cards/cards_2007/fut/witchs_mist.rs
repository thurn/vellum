// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Mist {2}{B}
//! Enchantment
//!
//! {2}{B}, {T}: Destroy target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread ea431c54dffc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchsMist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
