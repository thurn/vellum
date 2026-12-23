// Generated from the card store by `just card header`: notes go below the end marker.
//! First-Time Flyer {1}{U}
//! Creature — Human Pilot Ally, 1/2
//!
//! Flying
//! This creature gets +1/+1 as long as there's a Lesson card in your graveyard.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstTimeFlyer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Lesson),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLYER: &str = Card::FirstTimeFlyer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A Lesson card in your graveyard makes First-Time Flyer 2/3")
            .interaction(&[Card::EarthbendingLesson])
            .battlefield(P0, &[FLYER])
            .graveyard(P0, &[Card::EarthbendingLesson])
            .actions(&[ME.pt(FLYER, 2, 3)]),
        Scenario::new("Other cards and an opponent's Lesson leave First-Time Flyer 1/2")
            .interaction(&[Card::EarthbendingLesson])
            .battlefield(P0, &[FLYER])
            .graveyard(P0, &[Prop::Sorcery])
            .graveyard(P1, &[Card::EarthbendingLesson])
            .actions(&[ME.pt(FLYER, 1, 2)]),
    ];
}
