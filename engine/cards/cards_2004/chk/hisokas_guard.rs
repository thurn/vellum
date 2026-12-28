// Generated from the card store by `just card header`: notes go below the end marker.
//! Hisoka's Guard {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! You may choose not to untap this creature during your untap step.
//! {1}{U}, {T}: Target creature you control other than this creature has shroud for as long as this
//! creature remains tapped. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HisokasGuard
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
