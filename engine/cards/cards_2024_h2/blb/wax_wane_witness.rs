// Generated from the card store by `just card header`: notes go below the end marker.
//! Wax-Wane Witness {3}{W}
//! Creature — Bat Cleric, 2/4
//!
//! Flying, vigilance
//! Whenever you gain or lose life during your turn, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GAINS: Trigger = Trigger::gains_life(Players::You);
static LOSES: Trigger = Trigger::loses_life(Players::You).also(&GAINS);

pub static CARD: CardDef = Printed::WaxWaneWitness
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&LOSES)
        .only_if(&Condition::TurnOf(Players::You))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
