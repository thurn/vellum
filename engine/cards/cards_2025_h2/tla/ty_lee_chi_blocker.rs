// Generated from the card store by `just card header`: notes go below the end marker.
//! Ty Lee, Chi Blocker {2}{U}
//! Legendary Creature — Human Performer Ally, 2/1
//!
//! Flash
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When Ty Lee enters, tap up to one target creature. It doesn't untap during its controller's
//! untap step for as long as you control Ty Lee.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyLeeChiBlocker
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature().range(0, 1))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
                },
            ])),
    ])
    .card();
