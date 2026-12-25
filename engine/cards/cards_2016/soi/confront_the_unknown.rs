// Generated from the card store by `just card header`: notes go below the end marker.
//! Confront the Unknown {G}
//! Instant
//!
//! Investigate, then target creature gets +1/+1 until end of turn for each Clue you control.
//! (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 02e164e15817, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ConfrontTheUnknown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            investigate(),
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Clue),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Clue),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
