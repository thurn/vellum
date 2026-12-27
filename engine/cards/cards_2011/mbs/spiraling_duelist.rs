// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiraling Duelist {2}{R}{R}
//! Creature — Human Berserker, 3/1
//!
//! Metalcraft — This creature has double strike as long as you control three or more artifacts.
// End of the generated card header.
// Provisional (unread 3172593a6db7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiralingDuelist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
