// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Manipulation {3}{B}{G}
//! Sorcery
//!
//! Until end of turn, creatures you control get +2/+2 and gain menace and "Whenever this creature
//! attacks, you gain 1 life." (A creature with menace can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread 3694fcb1e29c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootManipulation
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::MENACE),
            Modification::grant(0),
        ],
        Duration::EndOfTurn,
    ))])
    .grants(&[whenever_attacks(&gain_life(you(), 1))])
    .card();
