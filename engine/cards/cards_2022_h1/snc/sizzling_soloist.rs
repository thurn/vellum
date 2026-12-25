// Generated from the card store by `just card header`: notes go below the end marker.
//! Sizzling Soloist {3}{R}
//! Creature — Human Citizen, 3/2
//!
//! Alliance — Whenever another creature you control enters, target creature an opponent controls
//! can't block this turn. If this is the second time this ability has resolved this turn, that
//! creature attacks during its controller's next combat phase if able.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SizzlingSoloist
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::Another(creature_you_control()),
    ))
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        Filter::Whose(&Players::EachOpponent),
    ])))
    .effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(target()),
                    when: When::AsUsual,
                },
                Duration::ControllersNextCombat,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
