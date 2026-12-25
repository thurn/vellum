// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Stablemaster {1}{G}
//! Creature — Human Scout, 2/2
//!
//! Reach
//! {T}: Add {G}.
//! {T}: Add two mana of any one color. Spend this mana only to cast Mount or Vehicle spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidStablemaster
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mount),
                Filter::Subtype(Subtype::Vehicle),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
