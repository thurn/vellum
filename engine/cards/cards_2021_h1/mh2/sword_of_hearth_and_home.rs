// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Hearth and Home {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from green and from white.
//! Whenever equipped creature deals combat damage to a player, exile up to one target creature you
//! own, then search your library for a basic land card. Put both cards onto the battlefield under
//! your control, then shuffle.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, PutOnto, Subject};

pub static CARD: CardDef = Printed::SwordOfHearthAndHome
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::KeepWithoutShuffle,
            ),
            put_onto_battlefield(&PutOnto {
                objects: Objects::And(&Objects::ExiledThisWay, &Objects::Those),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            shuffle(you()),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
