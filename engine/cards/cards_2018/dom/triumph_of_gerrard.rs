// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumph of Gerrard {1}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Put a +1/+1 counter on target creature you control with the greatest power.
//! III — Target creature you control with the greatest power gains flying, first strike, and
//! lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "target creature you control with the greatest power"
const GREATEST: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::GreatestOfController(Stat::Power, Types::CREATURE),
    ]),
);

pub static CARD: CardDef = Printed::TriumphOfGerrard
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&GREATEST)
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::chapter(3).target(&GREATEST).effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
