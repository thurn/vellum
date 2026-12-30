// Generated from the card store by `just card header`: notes go below the end marker.
//! Balan, Wandering Knight {2}{W}{W}
//! Legendary Creature — Cat Knight, 3/3
//!
//! First strike
//! Balan has double strike as long as two or more Equipment are attached to it.
//! {1}{W}: Attach all Equipment you control to Balan.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT_ON_IT: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::AttachedTo(&Objects::This),
]);

pub static CARD: CardDef = Printed::BalanWanderingKnight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(EQUIPMENT_ON_IT)),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&attach(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ])),
            this(),
        )),
    ])
    .card();
