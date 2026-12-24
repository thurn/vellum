// Generated from the card store by `just card header`: notes go below the end marker.
//! War Machine, Avenging Arsenal {4}{R}
//! Legendary Artifact Creature — Human Hero, 3/5
//!
//! Flying
//! Whenever War Machine attacks, attacking modified creatures you control gain double strike until
//! end of turn. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (unread 530bb329b674, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarMachineAvengingArsenal
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
            Filter::Modified,
        ])),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
