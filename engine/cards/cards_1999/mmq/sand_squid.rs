// Generated from the card store by `just card header`: notes go below the end marker.
//! Sand Squid {3}{U}
//! Creature — Squid Beast, 2/2
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! You may choose not to untap this creature during your untap step.
//! {T}: Tap target creature. That creature doesn't untap during its controller's untap step for as
//! long as this creature remains tapped.
// End of the generated card header.
// Provisional (unread a5eb67f8bdb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandSquid
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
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
