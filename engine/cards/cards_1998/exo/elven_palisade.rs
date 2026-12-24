// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Palisade {G}
//! Enchantment
//!
//! Sacrifice a Forest: Target attacking creature gets -3/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 51ba82de9fd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenPalisade
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Forest,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
