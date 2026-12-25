// Generated from the card store by `just card header`: notes go below the end marker.
//! Sardian Cliffstomper {1}{R}
//! Creature — Minotaur Barbarian, 0/4
//!
//! As long as it's your turn and you control four or more Mountains, this creature gets +X/+0,
//! where X is the number of Mountains you control.
// End of the generated card header.
// Provisional (unread f0678e5b7872, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SardianCliffstomper
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
        ])),
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })
    .where_x()])
    .card();
