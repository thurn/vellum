// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirsdag Flayer {1}{B}
//! Creature — Human Cleric, 1/1
//!
//! {3}{B}, {T}, Sacrifice a Human: Destroy target creature.
// End of the generated card header.
// Provisional (unread d4fd58885ffe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirsdagFlayer
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Human)),
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&destroy(target()))])
    .card();
