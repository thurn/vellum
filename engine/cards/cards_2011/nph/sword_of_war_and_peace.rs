// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of War and Peace {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from red and from white.
//! Whenever equipped creature deals combat damage to a player, this Equipment deals damage to that
//! player equal to the number of cards in their hand and you gain 1 life for each card in your
//! hand.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfWarAndPeace
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::RED)),
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&hand_of(&that_player())),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            },
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();
