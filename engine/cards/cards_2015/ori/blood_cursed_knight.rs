// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood-Cursed Knight {1}{W}{B}
//! Creature — Vampire Knight, 3/2
//!
//! As long as you control an enchantment, this creature gets +1/+1 and has lifelink. (Damage dealt
//! by this creature also causes you to gain that much life.)
// End of the generated card header.
// Phase draft 87697260c3a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodCursedKnight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
    })])
    .card();
