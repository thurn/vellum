// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Man of the Sea {1}{U}{U}
//! Creature — Djinn, 2/3
//!
//! You may choose not to untap this creature during your untap step.
//! {T}: Gain control of target creature with power less than or equal to this creature's power for
//! as long as this creature remains tapped and that creature's power remains less than or equal to
//! this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Power less than or equal to this creature's power", of the target and for as long as the effect
/// lasts.
const WEAKER: Filter = Filter::stat(Stat::Power, Comparison::AtMost, StatValue::SourcePower);

pub static CARD: CardDef = Printed::OldManOfTheSea
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), WEAKER]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSourceTappedAnd(&WEAKER),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
