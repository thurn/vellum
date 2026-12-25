// Generated from the card store by `just card header`: notes go below the end marker.
//! Improvised Arsenal {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each artifact you control.
//! {4}{R}: Create a token that's a copy of this Equipment.
//! Equip {R}
// End of the generated card header.
// Provisional (unread 4a4a97afcd0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImprovisedArsenal
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{4}{R}"))).effect(&create_copy(you(), this())),
        Ability::equip(mana("{R}")),
    ])
    .card();
