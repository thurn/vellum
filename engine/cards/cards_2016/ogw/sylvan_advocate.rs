// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Advocate {1}{G}
//! Creature — Elf Druid Ally, 2/3
//!
//! Vigilance
//! As long as you control six or more lands, this creature and land creatures you control get
//! +2/+2.
// End of the generated card header.
// Provisional (unread 3e18c108b38e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanAdvocate
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::AnyOf(&[
            Filter::OneOf(&Objects::This),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]),
        ])),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(6),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
