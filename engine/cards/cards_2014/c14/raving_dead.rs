// Generated from the card store by `just card header`: notes go below the end marker.
//! Raving Dead {4}{B}
//! Creature — Zombie, 2/6
//!
//! Deathtouch
//! At the beginning of combat on your turn, choose an opponent at random. This creature attacks
//! that player this combat if able.
//! Whenever this creature deals combat damage to a player, that player loses half their life,
//! rounded down.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_THE_CHOSEN_PLAYER: RuleChange = RuleChange {
    players: Players::Chosen,
    what: Governed::AttacksPlayerIfAble(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::RavingDead
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
                change_rule(&ATTACKS_THE_CHOSEN_PLAYER, Duration::EndOfCombat),
            ]),
        ),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: false,
            },
        }),
    ])
    .card();
