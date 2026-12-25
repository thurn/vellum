// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Survivors {4}{G}
//! Creature — Human, 4/5
//!
//! Vigilance
//! Fateful hour — As long as you have 5 or less life, other creatures you control have vigilance.
// End of the generated card header.
// Provisional (unread b057a57ddb9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VillageSurvivors
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: Some(Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(5),
        )),
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Fateful hour")])
    .card();
