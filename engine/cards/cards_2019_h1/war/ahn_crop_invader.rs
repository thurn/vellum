// Generated from the card store by `just card header`: notes go below the end marker.
//! Ahn-Crop Invader {2}{R}
//! Creature — Zombie Minotaur Warrior, 2/2
//!
//! During your turn, this creature has first strike.
//! {1}, Sacrifice another creature: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 3bb36fbb18bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AhnCropInvader
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
