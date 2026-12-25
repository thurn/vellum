// Generated from the card store by `just card header`: notes go below the end marker.
//! Sachi, Daughter of Seshiro {2}{G}{G}
//! Legendary Creature — Snake Shaman, 1/3
//!
//! Other Snake creatures you control get +0/+1.
//! Shamans you control have "{T}: Add {G}{G}."
// End of the generated card header.
// Provisional (unread ed89ef0a8b97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SachiDaughterOfSeshiro
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Snake),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Shaman),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2))])
    .card();
