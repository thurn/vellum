// Generated from the card store by `just card header`: notes go below the end marker.
//! Possession Engine {3}{U}{U}
//! Artifact — Vehicle, 5/5
//!
//! When this Vehicle enters, gain control of target creature an opponent controls for as long as
//! you control this Vehicle. That creature can't attack or block for as long as you control this
//! Vehicle.
//! Crew 3
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHILE_CONTROLLED: Duration = Duration::WhileSource(SourceBound::YOU_CONTROL);

pub static CARD: CardDef = Printed::PossessionEngine
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], WHILE_CONTROLLED),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack {
                            attackers: target(),
                            unless_defender_controls: None,
                        },
                        when: When::Never,
                    },
                    WHILE_CONTROLLED,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    WHILE_CONTROLLED,
                ),
            ])),
        Ability::crew(3),
    ])
    .card();
