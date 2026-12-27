// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Loyalist {R}
//! Creature — Goblin Soldier, 1/1
//!
//! Haste
//! Battalion — Whenever this creature and at least two other creatures attack, creatures you
//! control gain first strike and trample until end of turn and can't be blocked by creature tokens
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(Filter::All(&[creature(), yours()]));

pub static CARD: CardDef = Printed::LegionLoyalist
    .keywords(Keywords::HASTE)
    .abilities(&[battalion(&sequence(&[
        modify(
            YOUR_CREATURES,
            &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
            )],
            Duration::EndOfTurn,
        ),
        change_rule(
            &blocked_by(
                YOUR_CREATURES,
                BlockedBy::Matching(&Filter::All(&[creature(), Filter::Token])),
            ),
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
