// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Blooming Dawn {5}{W}{W}{W}
//! Legendary Creature — Spirit, 4/6
//!
//! Myojin of Blooming Dawn enters with an indestructible counter on it if you cast it from your
//! hand.
//! Remove an indestructible counter from Myojin of Blooming Dawn: Create a 1/1 colorless Spirit
//! creature token for each permanent you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Myojin of Blooming Dawn
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::MyojinOfBloomingDawn
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Indestructible,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(
            CounterKind::Indestructible,
        )]))
        .effect(&create_tokens_arriving(
            you(),
            &SPIRIT,
            Amount::Count(&permanents(Filter::Whose(&Players::You))),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
