// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar of Origins {2}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! {T}: Add one mana of any color. Spend this mana only to cast a creature spell of the chosen
//! type.
// End of the generated card header.
// Provisional (unread e6fd3e8b6579, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarOfOrigins
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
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
