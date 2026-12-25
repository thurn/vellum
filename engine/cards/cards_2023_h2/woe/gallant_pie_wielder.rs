// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallant Pie-Wielder {2}{W}
//! Creature — Dwarf Knight, 2/3
//!
//! First strike
//! Celebration — This creature has double strike as long as two or more nonland permanents entered
//! the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallantPieWielder
    .keywords(Keywords::FIRST_STRIKE)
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
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
