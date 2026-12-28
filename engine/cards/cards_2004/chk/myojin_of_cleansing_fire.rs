// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Cleansing Fire {5}{W}{W}{W}
//! Legendary Creature — Spirit, 4/6
//!
//! Myojin of Cleansing Fire enters with a divinity counter on it if you cast it from your hand.
//! Myojin of Cleansing Fire has indestructible as long as it has a divinity counter on it.
//! Remove a divinity counter from Myojin of Cleansing Fire: Destroy all other creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_FROM_YOUR_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);

pub static CARD: CardDef = Printed::MyojinOfCleansingFire
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Divinity,
            &Amount::Fixed(1),
        ))
        .only_if(&CAST_FROM_YOUR_HAND),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(
                Objects::This,
                with_counter(CounterKind::Divinity),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Divinity)])).effect(
            &destroy(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
