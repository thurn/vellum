// Generated from the card store by `just card header`: notes go below the end marker.
//! Caller of Gales {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {1}{U}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 54075f30aadd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallerOfGales
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
