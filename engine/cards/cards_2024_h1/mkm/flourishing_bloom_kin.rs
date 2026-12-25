// Generated from the card store by `just card header`: notes go below the end marker.
//! Flourishing Bloom-Kin {1}{G}
//! Creature — Plant Elemental, 0/0
//!
//! This creature gets +1/+1 for each Forest you control.
//! Disguise {4}{G}
//! When this creature is turned face up, search your library for up to two Forest cards and reveal
//! them. Put one of them onto the battlefield tapped and the other into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Forest you control."
const FORESTS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Forest),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::FlourishingBloomKin
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&FORESTS),
                &Amount::Count(&FORESTS),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Forest),
            count: Amount::Fixed(2),
            found: Found::Split {
                first: PutTo::Battlefield { tapped: true },
                rest: PutTo::Hand { reveal: true },
            },
        }),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{G}")))])
    .card();
