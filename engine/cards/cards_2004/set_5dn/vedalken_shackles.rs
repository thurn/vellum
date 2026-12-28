// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Shackles {3}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}: Gain control of target creature with power less than or equal to the number of Islands
//! you control for as long as this artifact remains tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ISLANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Island),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::VedalkenShackles
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::Power, Comparison::AtMost, StatValue::Amount(&ISLANDS)),
            ])))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
