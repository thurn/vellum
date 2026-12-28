// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Hellkite {2}{R}{R}
//! Creature — Dragon, 6/5
//!
//! Flying, haste
//! At the beginning of combat on your turn, choose an opponent at random that this creature didn't
//! attack during your last combat. This creature attacks that player this combat if able. If you
//! can't choose an opponent this way, tap this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_THE_CHOSEN_PLAYER: RuleChange = RuleChange {
    players: Players::Chosen,
    what: Governed::AttacksPlayerIfAble(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TerritorialHellkite
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: true,
                }),
                if_else(
                    Condition::Did,
                    &change_rule(&ATTACKS_THE_CHOSEN_PLAYER, Duration::EndOfCombat),
                    &Effect::Tap(this()),
                ),
            ]),
        ),
    ])
    .card();
