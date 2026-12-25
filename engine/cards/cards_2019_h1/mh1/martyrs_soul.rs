// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr's Soul {2}{W}
//! Creature — Spirit Soldier, 3/2
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, if you control no tapped lands, put two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread e568d6c9e7a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrsSoul
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Tapped,
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
