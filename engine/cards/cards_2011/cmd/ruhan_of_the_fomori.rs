// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruhan of the Fomori {1}{U}{R}{W}
//! Legendary Creature — Giant Warrior, 7/7
//!
//! At the beginning of combat on your turn, choose an opponent at random. Ruhan attacks that player
//! this combat if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_THE_CHOSEN_PLAYER: RuleChange = RuleChange {
    players: Players::Chosen,
    what: Governed::AttacksPlayerIfAble(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::RuhanOfTheFomori
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
                change_rule(&ATTACKS_THE_CHOSEN_PLAYER, Duration::EndOfCombat),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
