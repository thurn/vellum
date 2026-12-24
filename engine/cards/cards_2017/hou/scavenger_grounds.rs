// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenger Grounds
//! Land — Desert
//!
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice a Desert: Exile all graveyards.
// End of the generated card header.
// Provisional (unread 9ca43350667d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengerGrounds
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .effect(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        })),
    ])
    .card();
