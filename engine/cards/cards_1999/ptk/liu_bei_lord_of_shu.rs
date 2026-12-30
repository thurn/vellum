// Generated from the card store by `just card header`: notes go below the end marker.
//! Liu Bei, Lord of Shu {3}{W}{W}
//! Legendary Creature — Human Soldier, 2/4
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Liu Bei gets +2/+2 as long as you control a permanent named Guan Yu, Sainted Warrior or a
//! permanent named Zhang Fei, Fierce Warrior.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiuBeiLordOfShu
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Any(&[
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Guan Yu, Sainted Warrior"),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Zhang Fei, Fierce Warrior"),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
