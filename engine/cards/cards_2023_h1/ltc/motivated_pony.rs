// Generated from the card store by `just card header`: notes go below the end marker.
//! Motivated Pony {4}{G}
//! Creature — Horse, 3/3
//!
//! Trample, haste
//! Whenever this creature attacks, attacking creatures get +1/+1 until end of turn. If a Food
//! entered the battlefield under your control this turn, untap those creatures and they get an
//! additional +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
]));

const FOOD_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &Filter::Subtype(Subtype::Food),
    another: false,
};

pub static CARD: CardDef = Printed::MotivatedPony
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[whenever_attacks(&sequence(&[
        modify(
            ATTACKING_CREATURES,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            FOOD_ENTERED,
            &sequence(&[
                Effect::Untap(those()),
                modify(
                    those(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ]))])
    .card();
