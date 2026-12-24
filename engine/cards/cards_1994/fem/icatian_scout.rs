// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Scout {W}
//! Creature — Human Soldier Scout, 1/1
//!
//! {1}, {T}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 93b5d1115489, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianScout
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
