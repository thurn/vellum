// Generated from the card store by `just card header`: notes go below the end marker.
//! Make a Stand {2}{W}
//! Instant
//!
//! Creatures you control get +1/+0 and gain indestructible until end of turn. (Damage and effects
//! that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (unread f4ba775e5169, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeAStand
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
