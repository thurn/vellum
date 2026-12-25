// Generated from the card store by `just card header`: notes go below the end marker.
//! Vibranium Strike Gauntlets {4}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +3/+0 and has trample and "Whenever this creature deals combat damage to
//! a player, draw a card."
//! Equip {3}
// End of the generated card header.
// Provisional (unread 4855e0e9caf3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VibraniumStrikeGauntlets
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
