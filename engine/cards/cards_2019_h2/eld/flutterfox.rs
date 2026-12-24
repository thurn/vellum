// Generated from the card store by `just card header`: notes go below the end marker.
//! Flutterfox {1}{W}
//! Creature — Fox, 2/2
//!
//! As long as you control an artifact or enchantment, this creature has flying.
// End of the generated card header.
// Provisional (unread 84e033fcf712, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flutterfox
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
