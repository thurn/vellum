// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of the Flame {1}{R}
//! Creature — Human Warrior, 1/1
//!
//! Trample
//! This creature gets +2/+2 for each Aura and Equipment attached to it.
// End of the generated card header.
// Provisional (unread 0c44300e6d7e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfTheFlame
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Subtype(Subtype::Equipment),
                    ]),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Subtype(Subtype::Equipment),
                    ]),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            PtSigns::Plus,
        )],
    })])
    .card();
