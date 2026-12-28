// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixidor, Reality Sculptor {3}{U}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Face-down creatures get +1/+1.
//! {2}{U}: Turn target face-down creature face up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE_DOWN: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::FaceDown]);

pub static CARD: CardDef = Printed::IxidorRealitySculptor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(FACE_DOWN),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(TargetKind::Permanent, FACE_DOWN))
            .effect(&turn_face_up(target())),
    ])
    .card();
