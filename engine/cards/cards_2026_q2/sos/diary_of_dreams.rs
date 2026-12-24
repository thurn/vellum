// Generated from the card store by `just card header`: notes go below the end marker.
//! Diary of Dreams {2}
//! Artifact — Book
//!
//! Whenever you cast an instant or sorcery spell, put a page counter on this artifact.
//! {5}, {T}: Draw a card. This ability costs {1} less to activate for each page counter on this
//! artifact.
// End of the generated card header.
// Provisional (unread 5c0375035c18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiaryOfDreams
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_counters(this(), CounterKind::Page, 1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Counters(Objects::This, CounterKind::Page))
            .effect(&draw(you(), 1)),
    ])
    .card();
