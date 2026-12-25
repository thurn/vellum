// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Berserker {3}{R}
//! Creature — Human Soldier Berserker, 2/3
//!
//! Whenever this creature attacks, if you control no untapped lands, it gets +3/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 232f53dd463e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonBerserker
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Not(&Filter::Tapped),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
