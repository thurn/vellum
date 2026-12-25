// Generated from the card store by `just card header`: notes go below the end marker.
//! Siegfried, Famed Swordsman {3}{B}
//! Legendary Creature — Human Warrior Rogue, 2/2
//!
//! Menace
//! When Siegfried enters, mill three cards. Then put X +1/+1 counters on Siegfried, where X is
//! twice the number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread e7078e1cf826, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegfriedFamedSwordsman
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            mill(you(), 3),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Times(
                    2,
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    )),
                ),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name)])])
    .card();
