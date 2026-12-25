// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Weaver {1}{R}
//! Creature — Human Wizard, 2/1
//!
//! {2}: Target black or green creature gains haste until end of turn. (It can attack and {T} this
//! turn.)
// End of the generated card header.
// Provisional (unread 00a57e1d1435, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageWeaver
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLACK),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
