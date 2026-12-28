// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleaming Bastion
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {W} or {U}. Activate only if this land entered this turn or if you control a basic
//! land.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This land entered this turn or if you control a basic land".
const OPEN: Condition = Condition::Any(&[
    Condition::EnteredThisTurn(this()),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
            yours(),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::GleamingBastion
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).only_if(&OPEN),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).only_if(&OPEN),
    ])
    .card();
