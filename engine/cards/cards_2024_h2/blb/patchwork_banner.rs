// Generated from the card store by `just card header`: notes go below the end marker.
//! Patchwork Banner {3}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 1f4aafa377ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatchworkBanner
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
