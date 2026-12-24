// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpha Kavu {2}{G}
//! Creature — Kavu, 2/2
//!
//! {1}{G}: Target Kavu creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 8c1dfec944c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlphaKavu
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Kavu),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
