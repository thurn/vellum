// Generated from the card store by `just card header`: notes go below the end marker.
//! Training Compound
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R} or {G}. Activate only if this land entered this turn or if you control a basic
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

pub static CARD: CardDef = Printed::TrainingCompound
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).only_if(&OPEN),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).only_if(&OPEN),
    ])
    .card();
