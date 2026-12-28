// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebird, Blazing Ranger {2}{R}
//! Legendary Creature — Human Ranger Hero, 1/3
//!
//! Flying
//! Whenever Firebird attacks, other attacking creatures get +X/+0 until end of turn, where X is
//! Firebird's power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebirdBlazingRanger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
