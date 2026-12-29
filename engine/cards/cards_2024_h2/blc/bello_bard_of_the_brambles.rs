// Generated from the card store by `just card header`: notes go below the end marker.
//! Bello, Bard of the Brambles {1}{R}{G}
//! Legendary Creature — Raccoon Bard, 3/3
//!
//! During your turn, each non-Equipment artifact and non-Aura enchantment you control with mana
//! value 4 or greater is a 4/4 Elemental creature in addition to its other types and has
//! indestructible, haste, and "Whenever this creature deals combat damage to a player, draw a
//! card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelloBardOfTheBrambles
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Subtype(Subtype::Equipment)),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                ]),
            ]),
            Filter::Whose(&Players::You),
            mana_value_at_least(4),
        ])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Elemental),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
            Modification::grant(0),
        ],
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
