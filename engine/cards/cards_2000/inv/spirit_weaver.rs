// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Weaver {1}{W}
//! Creature — Human Wizard, 2/1
//!
//! {2}: Target green or blue creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4385dee552a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritWeaver
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
