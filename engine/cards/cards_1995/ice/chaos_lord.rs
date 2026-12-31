// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Lord {4}{R}{R}{R}
//! Creature — Human, 7/7
//!
//! First strike
//! At the beginning of your upkeep, target opponent gains control of this creature if the number of
//! permanents is even.
//! This creature can attack as though it had haste unless it entered this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PERMANENTS: Amount = Amount::Count(&permanents(Filter::Any));
/// The number of permanents is even: it is twice its half.
const EVEN: Condition = Condition::Compare(
    PERMANENTS,
    Comparison::Equal,
    Amount::Times(
        2,
        &Amount::Half {
            of: &PERMANENTS,
            round_up: false,
        },
    ),
);

pub static CARD: CardDef = Printed::ChaosLord
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&if_then(
                EVEN,
                &modify(
                    this(),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
            )),
        Ability::rule_change(&attack_as_though_hasty(this(), None))
            .only_if(&Condition::Not(&Condition::EnteredThisTurn(this()))),
    ])
    .card();
