// Generated from the card store by `just card header`: notes go below the end marker.
//! Idol of the Deep King {2}{R}
//! Artifact
//!
//! Flash
//! When this artifact enters, it deals 2 damage to any target.
//! Craft with artifact {2}{R} ({2}{R}, Exile this artifact, Exile another artifact you control or
//! an artifact card from your graveyard: Return this card transformed under its owner's control.
//! Craft only as a sorcery.)
//!
//! Sovereign's Macuahuitl
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+0.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::IdolOfTheDeepKing,
    PrintedShape::IdolOfTheDeepKing,
    &[
        Printed::IdolOfTheDeepKing
            .keywords(Keywords::FLASH)
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::any_target())
                    .effect(&deal_damage_to_any_target(2)),
                Ability::craft(Cost::of(
                    mana("{2}{R}"),
                    &CostPart::craft(Chosen::materials(
                        Filter::Types(Types::ARTIFACT),
                        Measure::Count(1),
                    )),
                )),
            ]),
        Printed::SovereignsMacuahuitl.abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::permanent(creature_you_control()))
                .effect(&attach(this(), target())),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(2, 0)],
            }),
            Ability::equip(mana("{2}")),
        ]),
    ],
);
