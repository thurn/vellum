// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunstone {3}
//! Artifact
//!
//! {2}, Sacrifice a snow land: Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (unread 3f2ba58f5cc0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunstone
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::SNOW),
        ]))],
    ))
    .effect(&prevent_damage(
        Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            },
        ),
        Prevention::All,
        None,
        PreventSide::To,
        true,
    ))])
    .card();
