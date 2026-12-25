// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Body and Mind {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from green and from blue.
//! Whenever equipped creature deals combat damage to a player, you create a 2/2 green Wolf creature
//! token and that player mills ten cards.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 47e8935f58e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sword of Body and Mind
use vellum_card::{Dealing, DealtTo, Subject};
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::SwordOfBodyAndMind
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            create_tokens(you(), &WOLF, 1),
            mill(that_player(), 10),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&WOLF]);
