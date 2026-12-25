// Generated from the card store by `just card header`: notes go below the end marker.
//! Camaraderie {4}{G}{W}
//! Sorcery
//!
//! You gain X life and draw X cards, where X is the number of creatures you control. Creatures you
//! control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 2cea48bc151a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Camaraderie
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        },
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        },
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
