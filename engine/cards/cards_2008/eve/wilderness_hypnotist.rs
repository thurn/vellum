// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilderness Hypnotist {2}{U}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! {T}: Target red or green creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 019efb92a698, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildernessHypnotist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
