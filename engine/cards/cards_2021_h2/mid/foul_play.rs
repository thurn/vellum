// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Play {1}{B}
//! Sorcery
//!
//! Destroy target creature with power 2 or less. Investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread ac242dd45f7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::FoulPlay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&sequence(&[destroy(target()), investigate()]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
