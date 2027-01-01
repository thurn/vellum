// Generated from the card store by `just card header`: notes go below the end marker.
//! Anzrag, the Quake-Mole {2}{R}{G}
//! Legendary Creature — Mole God, 8/4
//!
//! Whenever Anzrag becomes blocked, untap each creature you control. After this phase, there is an
//! additional combat phase.
//! {3}{R}{R}{G}{G}: Anzrag must be blocked each combat this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MUST_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBeBlocked(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::AnzragTheQuakeMole
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ])),
        Ability::activated(Cost::mana(mana("{3}{R}{R}{G}{G}")))
            .effect(&change_rule(&MUST_BE_BLOCKED, Duration::EndOfTurn)),
    ])
    .card();
