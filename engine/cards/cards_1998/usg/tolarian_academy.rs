// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Academy
//! Legendary Land
//!
//! {T}: Add {U} for each artifact you control.
// End of the generated card header.
// Provisional (unread 0158c8ec540d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianAcademy
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Blue,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        )],
    )])
    .card();
