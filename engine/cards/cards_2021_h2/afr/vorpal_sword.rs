// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorpal Sword {B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has deathtouch.
//! {5}{B}{B}{B}: Until end of turn, this Equipment gains "Whenever equipped creature deals combat
//! damage to a player, that player loses the game."
//! Equip {B}{B}
// End of the generated card header.
// Provisional (unread 2374eec119be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VorpalSword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::activated(Cost::mana(mana("{5}{B}{B}{B}"))).effect(&modify(
            this(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{B}{B}")),
    ])
    .grants(&[Ability::triggered(&Trigger::deals_damage(
        Subject::AttachedTo,
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&lose_game(that_player()))])
    .card();
