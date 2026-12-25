// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindred Boon {2}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! {1}{W}: Put a divinity counter on target creature you control of the chosen type.
//! Each creature you control with a divinity counter on it has indestructible.
// End of the generated card header.
// Provisional (unread 1cf079dd13b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindredBoon
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Divinity, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::Divinity),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
