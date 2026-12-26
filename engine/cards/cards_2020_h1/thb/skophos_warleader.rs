// Generated from the card store by `just card header`: notes go below the end marker.
//! Skophos Warleader {4}{R}
//! Creature — Minotaur Warrior, 4/5
//!
//! {R}, Sacrifice another creature or an enchantment: This creature gets +1/+0 and gains menace
//! until end of turn. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkophosWarleader
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]))],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::MENACE),],
            Duration::EndOfTurn,
        )),
    ])
    .card();
