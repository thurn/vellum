// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunt the Hunter {G}
//! Sorcery
//!
//! Target green creature you control gets +2/+2 until end of turn. It fights target green creature
//! an opponent controls.
// End of the generated card header.
// Provisional (unread aa99da91a3eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntTheHunter
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Colors(Colors::GREEN),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Colors(Colors::GREEN),
                ]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
