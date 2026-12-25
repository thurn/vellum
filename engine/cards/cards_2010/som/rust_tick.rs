// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust Tick {3}
//! Artifact Creature — Insect, 1/3
//!
//! You may choose not to untap this creature during your untap step.
//! {1}, {T}: Tap target artifact. It doesn't untap during its controller's untap step for as long
//! as this creature remains tapped.
// End of the generated card header.
// Provisional (unread d41943ad693e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustTick
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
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
