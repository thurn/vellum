// Generated from the card store by `just card header`: notes go below the end marker.
//! Realm Seekers {4}{G}{G}
//! Creature — Elf Scout, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the total number of cards in all
//! players' hands.
//! {2}{G}, Remove a +1/+1 counter from this creature: Search your library for a land card, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealmSeekers
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&hand_of(&Players::EachPlayer)),
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&search(
            you(),
            Filter::Types(Types::LAND),
            Found::RevealToHand,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
