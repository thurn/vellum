// Generated from the card store by `just card header`: notes go below the end marker.
//! Distemper of the Blood {1}{R}
//! Sorcery
//!
//! Target creature gets +2/+2 and gains trample until end of turn.
//! Madness {R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 66949e9631c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistemperOfTheBlood
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{R}"))])
    .card();
