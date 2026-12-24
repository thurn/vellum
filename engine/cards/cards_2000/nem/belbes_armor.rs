// Generated from the card store by `just card header`: notes go below the end marker.
//! Belbe's Armor {3}
//! Artifact
//!
//! {X}, {T}: Target creature gets -X/+X until end of turn.
// End of the generated card header.
// Provisional (unread a49557ce62d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelbesArmor
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::pt_by(
                    &Amount::X,
                    &Amount::X,
                    PtSigns::MinusPlus,
                )],
                Duration::EndOfTurn,
            ))],
    )
    .card();
