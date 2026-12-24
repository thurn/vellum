// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Wise Counselor {3}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 5
//!
//! +2: You gain 1 life for each creature you control.
//! −3: Creatures you control get +2/+2 until end of turn.
//! −9: Put X +1/+1 counters on target creature, where X is your life total.
// End of the generated card header.
// Provisional (unread 2a5ec1966b1a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjaniWiseCounselor
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::activated(Cost::loyalty(-3)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-9))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Life(Players::You),
            }),
    ])
    .card();
