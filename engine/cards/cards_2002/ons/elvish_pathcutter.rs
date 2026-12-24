// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Pathcutter {3}{G}
//! Creature — Elf Scout, 1/2
//!
//! {2}{G}: Target Elf creature gains forestwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Forest.)
// End of the generated card header.
// Provisional (unread 0401563691b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishPathcutter
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Elf),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FORESTWALK)],
            Duration::EndOfTurn,
        ))])
    .card();
