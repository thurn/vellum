// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthblighter {1}{B}
//! Creature — Human Cleric, 1/1
//!
//! {2}{B}, {T}, Sacrifice a Goblin: Destroy target land.
// End of the generated card header.
// Provisional (unread 988e969440a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Earthblighter
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Goblin)),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&destroy(target()))])
    .card();
