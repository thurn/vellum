// Generated from the card store by `just card header`: notes go below the end marker.
//! Unclaimed Territory
//! Land
//!
//! As this land enters, choose a creature type.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen
//! type.
// End of the generated card header.
// Provisional (unread 34d8fac39c94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnclaimedTerritory
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
