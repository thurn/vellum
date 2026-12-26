// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Embercat {1}{R}
//! Creature — Elemental Cat, 2/2
//!
//! {T}: Add {R}. Spend this mana only to cast an Elemental spell or a Chandra planeswalker spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasEmbercat
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Elemental),
                Filter::All(&[
                    Filter::Subtype(Subtype::Chandra),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
