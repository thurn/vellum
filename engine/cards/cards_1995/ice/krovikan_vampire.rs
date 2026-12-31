// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Vampire {3}{B}{B}
//! Creature — Vampire, 3/3
//!
//! At the beginning of each end step, if a creature dealt damage by this creature this turn died,
//! put that card onto the battlefield under your control. Sacrifice it when you lose control of
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanVampire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Is(
                Objects::DiedThisTurnDamagedByThis,
                Filter::Any,
            ))
            .effect(&sequence(&[
                put_onto_battlefield(&onto_battlefield_under(
                    Objects::DiedThisTurnDamagedByThis,
                    Players::You,
                )),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::NEXT_LOST).effect(&sacrifice(Objects::CarriedYouControl)),
    ])
    .wordings(&[Wording::of(1).says_time_last()])
    .card();
