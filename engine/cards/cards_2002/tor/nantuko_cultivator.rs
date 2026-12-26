// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Cultivator {3}{G}
//! Creature — Insect Druid, 2/2
//!
//! When this creature enters, you may discard any number of land cards. Put that many +1/+1
//! counters on this creature and draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoCultivator
    .abilities(&[when_enters(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), land()),
            Prompt::new(Purpose::Discard).most(u16::MAX),
        ),
        discard_cards(those()),
        with_saved_count(
            &Amount::ThatMany,
            &sequence(&[
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Carried,
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Carried,
                },
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop, Join::And])])
    .card();
