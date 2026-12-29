// Generated from the card store by `just card header`: notes go below the end marker.
//! Homeward Path
//! Land
//!
//! {T}: Add {C}.
//! {T}: Each player gains control of all creatures they own.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomewardPath
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP).effect(&for_each_object(
            permanents(Filter::Types(Types::CREATURE)),
            &modify(
                Objects::Each,
                &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
                Duration::Indefinite,
            ),
        )),
    ])
    .card();
