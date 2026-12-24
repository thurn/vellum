// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Chosen {2}
//! Legendary Artifact
//!
//! {T}: Target legendary creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 1559bedc4687, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordOfTheChosen
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
