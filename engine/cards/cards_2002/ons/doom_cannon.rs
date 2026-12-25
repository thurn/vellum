// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Cannon {6}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! {3}, {T}, Sacrifice a creature of the chosen type: This artifact deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread d07a61ee2a4d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomCannon
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Chosen(ChosenKind::CreatureType),
                ])),
            ],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
