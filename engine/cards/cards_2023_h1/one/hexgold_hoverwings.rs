// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexgold Hoverwings {3}{W}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature has flying.
//! Creatures you control that are equipped get +1/+0.
//! Equip {2}{W}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::HexgoldHoverwings
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Equipped,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(mana("{2}{W}")),
    ])
    .card()
    .creating(&[&REBEL]);
