// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Elite {3}{U}
//! Creature — Human Wizard, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the number of instant and sorcery
//! cards in all graveyards.
//! {2}{U}, Remove a +1/+1 counter from this creature: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyElite
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                instant_or_sorcery(),
            )),
        )),
        Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
