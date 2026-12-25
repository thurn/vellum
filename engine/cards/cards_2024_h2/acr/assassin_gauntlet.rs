// Generated from the card store by `just card header`: notes go below the end marker.
//! Assassin Gauntlet {2}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to up to one target creature you control. Tap all
//! creatures target opponent controls.
//! Equipped creature gets +1/+1 and has "Whenever this creature deals combat damage to a player,
//! draw a card, then discard a card."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssassinGauntlet
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
                TargetSpec::opponent(),
            ])
            .effect(&sequence(&[
                attach(this(), target()),
                Effect::Tap(cards_in(
                    Zone::Battlefield,
                    &nth_target_player(1),
                    creature(),
                )),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
