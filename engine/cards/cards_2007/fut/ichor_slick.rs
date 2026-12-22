// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Slick {2}{B}
//! Sorcery
//!
//! Target creature gets -3/-3 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
//! Madness {3}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft d4f4c05e4aa4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorSlick
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{2}")),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{B}"))])
    .card();
