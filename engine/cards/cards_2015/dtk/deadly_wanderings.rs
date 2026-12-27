// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Wanderings {3}{B}{B}
//! Enchantment
//!
//! As long as you control exactly one creature, that creature gets +2/+0 and has deathtouch and
//! lifelink.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyWanderings
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::Equal,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
        ],
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
