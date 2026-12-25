// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Ball Guest {1}{R}
//! Creature — Human Peasant, 2/2
//!
//! Celebration — This creature gets +1/+1 and has trample as long as two or more nonland permanents
//! entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrandBallGuest
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
