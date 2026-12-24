// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragefire Hellkite {4}{R}{R}
//! Creature — Dragon, 5/3
//!
//! Flying
//! Whenever this creature attacks, you may sacrifice another creature. If you do, this creature
//! gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread ab615b7ed8ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagefireHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
        ),
        if_then(
            Condition::Did,
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
