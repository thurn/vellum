// Generated from the card store by `just card header`: notes go below the end marker.
//! Flinthoof Boar {1}{G}
//! Creature — Boar, 2/2
//!
//! This creature gets +1/+1 as long as you control a Mountain.
//! {R}: This creature gains haste until end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread b6f679f06697, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlinthoofBoar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
