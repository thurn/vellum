// Generated from the card store by `just card header`: notes go below the end marker.
//! Realm-Cloaked Giant {5}{W}{W}
//! Creature — Giant, 7/7
//!
//! Vigilance
//!
//! Cast Off {3}{W}{W}
//! Sorcery — Adventure
//!
//! Destroy all non-Giant creatures. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Provisional (unread e837a19f08e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RealmCloakedGiant,
    PrintedShape::RealmCloakedGiant,
    &[
        Printed::RealmCloakedGiant.keywords(Keywords::VIGILANCE),
        Printed::CastOff.abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(
            &[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Giant)),
            ],
        ))))]),
    ],
);
