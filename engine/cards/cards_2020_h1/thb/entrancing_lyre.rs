// Generated from the card store by `just card header`: notes go below the end marker.
//! Entrancing Lyre {3}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {X}, {T}: Tap target creature with power X or less. It doesn't untap during its controller's
//! untap step for as long as this artifact remains tapped.
// End of the generated card header.
// Provisional (unread f27001878dd7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntrancingLyre
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
                ]),
            ))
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
