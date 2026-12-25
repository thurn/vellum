// Generated from the card store by `just card header`: notes go below the end marker.
//! Armament Master {W}{W}
//! Creature — Kor Soldier, 2/2
//!
//! Other Kor creatures you control get +2/+2 for each Equipment attached to this creature.
// End of the generated card header.
// Provisional (unread a39ff9dedcd8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmamentMaster
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kor),
        ]))),
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            PtSigns::Plus,
        )],
    })])
    .card();
