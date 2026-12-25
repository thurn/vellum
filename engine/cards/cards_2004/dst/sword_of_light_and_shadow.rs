// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Light and Shadow {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from white and from black.
//! Whenever equipped creature deals combat damage to a player, you gain 3 life and you may return
//! up to one target creature card from your graveyard to your hand.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfLightAndShadow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::WHITE.union(Colors::BLACK))),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            gain_life(you(), 3),
            may(you(), &return_to_hand(target())),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
