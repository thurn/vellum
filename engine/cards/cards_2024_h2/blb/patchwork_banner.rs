// Generated from the card store by `just card header`: notes go below the end marker.
//! Patchwork Banner {3}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 1f4aafa377ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
