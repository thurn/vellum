// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpha Kavu {2}{G}
//! Creature — Kavu, 2/2
//!
//! {1}{G}: Target Kavu creature gets -1/+1 until end of turn.
// End of the generated card header.
// Phase draft 8c1dfec944c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
