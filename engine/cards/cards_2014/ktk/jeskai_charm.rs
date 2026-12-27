// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Charm {U}{R}{W}
//! Instant
//!
//! Choose one —
//! • Put target creature on top of its owner's library.
//! • Jeskai Charm deals 4 damage to target opponent or planeswalker.
//! • Creatures you control get +1/+1 and gain lifelink until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &put_into_library(target(), LibraryPosition::Top),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &deal_damage_to_any_target(4),
            &[TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            )],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
