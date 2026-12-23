// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Fragments {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! {5}{W}{W}: Exile this Equipment, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery.
//! Equip {1}
//!
//! Summon: Alexander
//! Enchantment Creature — Saga Construct, 4/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Prevent all damage that would be dealt to creatures you control this turn.
//! III — Tap all creatures your opponents control.
//! Flying
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CrystalFragments,
    PrintedShape::CrystalFragments,
    &[
        Printed::CrystalFragments.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::activated(Cost::mana(mana("{5}{W}{W}")))
                .as_a_sorcery()
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
            Ability::equip(mana("{1}")),
        ]),
        Printed::SummonAlexander
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::chapters::<1, 2>()
                    .effect(&prevent_all_damage(permanents(creature_you_control()))),
                Ability::chapter(3).effect(&Effect::Tap(permanents(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])))),
            ]),
    ],
);
