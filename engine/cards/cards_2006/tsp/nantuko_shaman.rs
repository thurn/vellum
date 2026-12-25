// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Shaman {2}{G}
//! Creature — Insect Shaman, 3/2
//!
//! When this creature enters, if you control no tapped lands, draw a card.
//! Suspend 1—{2}{G}{G} (Rather than cast this card from your hand, you may pay {2}{G}{G} and exile
//! it with a time counter on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread bed8b7d1678c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoShaman
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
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
            .effect(&draw(you(), 1)),
        Ability::suspend(1, mana("{2}{G}{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
