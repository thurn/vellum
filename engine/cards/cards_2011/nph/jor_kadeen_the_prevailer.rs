// Generated from the card store by `just card header`: notes go below the end marker.
//! Jor Kadeen, the Prevailer {3}{R}{W}
//! Legendary Creature — Human Warrior, 5/4
//!
//! First strike
//! Metalcraft — Creatures you control get +3/+0 as long as you control three or more artifacts.
// End of the generated card header.
// Provisional (unread a9d22bae6c16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JorKadeenThePrevailer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
