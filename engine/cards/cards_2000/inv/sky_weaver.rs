// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Weaver {1}{U}
//! Creature — Metathran Wizard, 2/1
//!
//! {2}: Target white or black creature gains flying until end of turn. (It can't be blocked except
//! by creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread 882825eb3854, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyWeaver
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLACK),
                ]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
