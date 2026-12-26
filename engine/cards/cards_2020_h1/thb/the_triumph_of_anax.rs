// Generated from the card store by `just card header`: notes go below the end marker.
//! The Triumph of Anax {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Until end of turn, target creature gains trample and gets +X/+0, where X is the
//! number of lore counters on this Saga.
//! IV — Target creature you control fights up to one target creature you don't control. (Each deals
//! damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheTriumphOfAnax
    .abilities(&[
        Ability::chapters::<1, 3>()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::Counters(Objects::This, CounterKind::Lore),
                        &Amount::Fixed(0),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
        Ability::chapter(4)
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
