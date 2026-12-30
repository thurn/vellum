// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Kangee {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! {U}, {T}: Target creature gains flying and becomes blue until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfKangee
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::SetColors(Colors::BLUE),
                ],
                Duration::EndOfTurn,
            ))],
    )
    .card();
