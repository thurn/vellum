// Generated from the card store by `just card header`: notes go below the end marker.
//! Faramir, Prince of Ithilien {2}{W}{U}
//! Legendary Creature — Human Noble, 3/3
//!
//! At the beginning of your end step, choose an opponent. At the beginning of that player's next
//! end step, you draw a card if they didn't attack you that turn. Otherwise, create three 1/1 white
//! Human Soldier creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::FaramirPrinceOfIthilien
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            choose_value(you(), ChosenKind::Opponent),
            delay_about(1, Players::Chosen),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::ThatPlayer).next()).effect(
            &if_else(
                Condition::Not(&Condition::AttackedPlayerThisTurn {
                    attacker: Players::ThatPlayer,
                    defender: Players::You,
                }),
                &draw(you(), 1),
                &create_tokens(you(), &HUMAN_SOLDIER, 3),
            ),
        ),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
