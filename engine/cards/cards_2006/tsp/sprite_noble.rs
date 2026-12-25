// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprite Noble {1}{U}{U}
//! Creature — Faerie Noble, 2/2
//!
//! Flying
//! Other creatures you control with flying get +0/+1.
//! {T}: Other creatures you control with flying get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 4e7f22ee539c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpriteNoble
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::activated(Cost::TAP).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
