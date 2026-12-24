// Generated from the card store by `just card header`: notes go below the end marker.
//! Kird Chieftain {3}{R}
//! Creature — Ape, 3/3
//!
//! This creature gets +1/+1 as long as you control a Forest.
//! {4}{G}: Target creature gets +2/+2 and gains trample until end of turn. (It can deal excess
//! combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread fa67c9c807f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KirdChieftain
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{4}{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
