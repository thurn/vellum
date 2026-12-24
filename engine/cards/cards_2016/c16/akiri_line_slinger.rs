// Generated from the card store by `just card header`: notes go below the end marker.
//! Akiri, Line-Slinger {R}{W}
//! Legendary Creature — Kor Soldier Ally, 0/3
//!
//! First strike, vigilance
//! Akiri gets +1/+0 for each artifact you control.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 35225f027336, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkiriLineSlinger
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
