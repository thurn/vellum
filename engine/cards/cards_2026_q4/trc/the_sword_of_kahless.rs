// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sword of Kahless {4}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has "Whenever this creature attacks, look at the top five cards
//! of your library. You may put a Klingon or Warrior creature card from among them onto the
//! battlefield. Put the rest on the bottom of your library in a random order."
//! Equip {2}
// End of the generated card header.
// Provisional (unread 4325ea566b38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSwordOfKahless
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[whenever_attacks(&dig_choose(
        you(),
        5,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Klingon),
                    Filter::Subtype(Subtype::Warrior),
                ]),
            ]),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
