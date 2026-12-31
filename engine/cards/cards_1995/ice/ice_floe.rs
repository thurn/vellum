// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Floe
//! Land
//!
//! You may choose not to untap this land during your untap step.
//! {T}: Tap target creature without flying that's attacking you. It doesn't untap during its
//! controller's untap step for as long as this land remains tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceFloe
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                Filter::AttackingPlayer(&Players::You),
            ])))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::TAPPED),
                },
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
