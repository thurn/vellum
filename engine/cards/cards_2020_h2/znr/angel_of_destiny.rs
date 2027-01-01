// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Destiny {3}{W}{W}
//! Creature — Angel Cleric, 2/6
//!
//! Flying, double strike
//! Whenever a creature you control deals combat damage to a player, you and that player each gain
//! that much life.
//! At the beginning of your end step, if you have at least 15 life more than your starting life
//! total, each player this creature attacked this turn loses the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIFTEEN_ABOVE_STARTING: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Plus(15, &Amount::StartingLife(Players::You)),
);

pub static CARD: CardDef = Printed::AngelOfDestiny
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::A(creature_you_control()),
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
            Effect::GainLife {
                player: Players::ThatPlayer,
                amount: Amount::Carried,
            },
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&FIFTEEN_ABOVE_STARTING)
            .effect(&Effect::Turn(TurnEffect::LoseGame(
                Players::AttackedByThisTurn(Objects::This),
            ))),
    ])
    .card();
