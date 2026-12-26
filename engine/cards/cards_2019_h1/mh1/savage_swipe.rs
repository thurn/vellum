// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Swipe {G}
//! Sorcery
//!
//! Target creature you control gets +2/+2 until end of turn if its power is 2. Then it fights
//! target creature you don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SavageSwipe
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
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(2)),
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
