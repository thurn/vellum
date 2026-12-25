// Generated from the card store by `just card header`: notes go below the end marker.
//! Persist {1}{B}
//! Sorcery
//!
//! Return target nonlegendary creature card from your graveyard to the battlefield with a -1/-1
//! counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Persist
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::MinusOne, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
