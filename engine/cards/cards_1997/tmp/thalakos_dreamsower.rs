// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Dreamsower {2}{U}
//! Creature — Thalakos Wizard, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! You may choose not to untap this creature during your untap step.
//! Whenever this creature deals damage to an opponent, tap target creature. That creature doesn't
//! untap during its controller's untap step for as long as this creature remains tapped.
// End of the generated card header.
// Provisional (unread 93fe70703f25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosDreamsower
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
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
    .card();
