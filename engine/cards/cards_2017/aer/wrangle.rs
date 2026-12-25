// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrangle {1}{R}
//! Sorcery
//!
//! Gain control of target creature with power 4 or less until end of turn. Untap that creature. It
//! gains haste until end of turn.
// End of the generated card header.
// Provisional (unread fac43967b4ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wrangle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(4)]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
