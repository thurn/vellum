// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud of Darkness {2}{B}{G}{G}
//! Legendary Creature — Avatar, 3/3
//!
//! Flying
//! Particle Beam — When Cloud of Darkness enters, target creature an opponent controls gets -X/-X
//! until end of turn, where X is the number of permanent cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PERMANENT_CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::PERMANENT),
));

pub static CARD: CardDef = Printed::CloudOfDarkness
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &PERMANENT_CARDS,
                &PERMANENT_CARDS,
            )],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Particle Beam")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
