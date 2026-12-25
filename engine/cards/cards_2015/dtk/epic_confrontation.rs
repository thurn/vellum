// Generated from the card store by `just card header`: notes go below the end marker.
//! Epic Confrontation {1}{G}
//! Sorcery
//!
//! Target creature you control gets +1/+2 until end of turn. It fights target creature you don't
//! control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 2922a22570db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicConfrontation
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 2)],
                Duration::EndOfTurn,
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
