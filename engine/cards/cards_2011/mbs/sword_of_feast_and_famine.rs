// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Feast and Famine {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from black and from green.
//! Whenever equipped creature deals combat damage to a player, that player discards a card and you
//! untap all lands you control.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfFeastAndFamine
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::BLACK.union(Colors::GREEN))),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            discard(that_player(), 1),
            Effect::Untap(permanents(Filter::All(&[land(), yours()]))),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
