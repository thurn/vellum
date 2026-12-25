// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Workshop
//! Land
//!
//! {T}: Add {C}{C}{C}. Spend this mana only to cast artifact spells.
// End of the generated card header.
// Provisional (unread 8db883fba8a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasWorkshop
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
