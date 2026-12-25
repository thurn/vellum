// Generated from the card store by `just card header`: notes go below the end marker.
//! Raiders' Spoils {3}{B}
//! Enchantment
//!
//! Creatures you control get +1/+0.
//! Whenever a Warrior you control deals combat damage to a player, you may pay 1 life. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread 728a67786fe5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::RaidersSpoils
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Warrior),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
