// Generated from the card store by `just card header`: notes go below the end marker.
//! All-Out Assault {2}{R}{W}{B}
//! Enchantment
//!
//! Creatures you control get +1/+1 and have deathtouch.
//! When this enchantment enters, if it's your main phase, there is an additional combat phase after
//! this phase followed by an additional main phase. When you next attack this turn, untap each
//! creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllOutAssault
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        when_enters(&sequence(&[
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            }),
            delay(2),
        ]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Phase(TurnPhase::Main),
        }),
        Ability::triggered(&Trigger::attack(Players::You).next_this_turn())
            .effect(&Effect::Untap(permanents(creature_you_control()))),
    ])
    .card();
