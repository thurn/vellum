// Generated from the card store by `just card header`: notes go below the end marker.
//! Deserter's Quarters {2}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {6}, {T}: Tap target creature. It doesn't untap during its controller's untap step for as long
//! as this artifact remains tapped.
// End of the generated card header.
// Provisional (unread e8afedc0fa6f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertersQuarters
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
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
