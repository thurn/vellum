// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Seeing Winds {7}{U}{U}{U}
//! Legendary Creature — Spirit, 3/3
//!
//! Myojin of Seeing Winds enters with a divinity counter on it if you cast it from your hand.
//! Myojin of Seeing Winds has indestructible as long as it has a divinity counter on it.
//! Remove a divinity counter from Myojin of Seeing Winds: Draw a card for each permanent you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_FROM_YOUR_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);

pub static CARD: CardDef = Printed::MyojinOfSeeingWinds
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
            &Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::Whose(&Players::You))),
            },
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
