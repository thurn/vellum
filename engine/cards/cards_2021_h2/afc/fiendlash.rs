// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiendlash {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has reach.
//! Whenever equipped creature is dealt damage, it deals damage equal to its power to target player
//! or planeswalker.
//! Equip {2}{R}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static TO_TARGET: Recipients = Recipients::target(SpecIx::new(0));

pub static CARD: CardDef = Printed::Fiendlash
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&damage_from(
            that_card(),
            &TO_TARGET,
            Amount::Power(that_card()),
        )),
        Ability::equip(mana("{2}{R}")),
    ])
    .card();
