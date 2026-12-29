// Generated from the card store by `just card header`: notes go below the end marker.
//! Celes, Rune Knight {1}{R}{W}{B}
//! Legendary Creature — Human Wizard Knight, 4/4
//!
//! When Celes enters, discard any number of cards, then draw that many cards plus one.
//! Whenever one or more other creatures you control enter, if one or more of them entered from a
//! graveyard or was cast from a graveyard, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelesRuneKnight
    .abilities(&[
        when_enters(&sequence(&[
            discard_up_to(you(), 255),
            Effect::Draw {
                player: you(),
                count: Amount::Plus(1, &Amount::ThatMany),
            },
        ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard),
                vellum_card::Subject::Another(creature_you_control()),
            )
            .batched(),
        )
        .effect(&add_counters(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
