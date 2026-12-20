// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Lieutenant {W}{W}
//! Creature — Human Soldier, 1/2
//!
//! {1}{W}: Target Soldier creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft d11721539ace: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianLieutenant
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Soldier),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
