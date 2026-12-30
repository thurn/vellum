// Generated from the card store by `just card header`: notes go below the end marker.
//! Erg Raiders {1}{B}
//! Creature — Human Warrior, 2/3
//!
//! At the beginning of your end step, if this creature didn't attack this turn, it deals 2 damage
//! to you unless it came under your control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErgRaiders
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::Is(
                Objects::This,
                Filter::AttackedThisTurn,
            )))
            .effect(&if_then(
                Condition::Not(&Condition::CameUnderControlThisTurn),
                &Effect::DealDamage {
                    to: Recipients::Players(you()),
                    amount: Amount::Fixed(2),
                },
            )),
    ])
    .card();
