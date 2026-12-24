// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossroads Consecrator {G}
//! Creature — Human Cleric, 1/2
//!
//! {G}, {T}: Target attacking Human gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 2d4816f6ab9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrossroadsConsecrator
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Human), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
